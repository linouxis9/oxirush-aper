#!/usr/bin/env python3
"""Compare the procedure, IE and extension sets with their ASN.1 definitions.

    python3 ../oxirush-aper/protocols/tests/extension_sets.py ngap

Run it from the directory of the crate, with the name of its protocol and with the ASN.1
modules where `build/asn1.sha256` lists them. It reads the ASN.1 by itself, and takes
nothing from the generator. The registry must match each ordered object set and each
procedure direction. Check the decoder and inspection tables for extension sets too.
"""
import pathlib
import re
import sys

NAME = r"[A-Za-z][A-Za-z0-9-]*"
SET = rf"\{{\s*\{{\s*({NAME})\s*\}}\s*\}}"


def definitions(asn):
    """The text of each definition of the modules, by its name, to the start of the next."""
    starts = list(re.finditer(rf"({NAME})\s*(?:[A-Z0-9]+-PROTOCOL-[A-Z]+\s*)?::=", asn))
    ends = [start.start() for start in starts[1:]] + [len(asn)]
    return {start[1]: asn[start.end() : end] for start, end in zip(starts, ends)}


def of_asn1(asn):
    """The extension set of each type of the modules, by the name of the type."""
    ids = re.findall(rf"\bid-({NAME})\s+Protocol(?:IE-|Extension)ID\s*::=\s*(\d+)", asn)
    ids = dict(ids)
    defined = definitions(asn)

    def objects(name):
        found = re.findall(rf"\{{\s*ID\s+id-({NAME})\s+CRITICALITY\s+(\w+)", defined[name])
        if len(found) != defined[name].count("CRITICALITY"):
            raise ValueError(f"{name}: unreadable extension")
        return [(int(ids[ie]), ie, criticality) for ie, criticality in found]

    single = rf"ProtocolIE-SingleContainer\s*{SET}"
    named = {name: re.match(rf"\s*{single}", text) for name, text in defined.items()}
    named = {name: found[1] for name, found in named.items() if found}
    sets = {}
    for name, text in defined.items():
        found = re.findall(rf"\bProtocolExtensionContainer\s*{SET}", text)
        if re.match(r"\s*CHOICE\b", text):
            found += re.findall(single, text)
            types = re.findall(rf"\b[a-z][A-Za-z0-9-]*\s+({NAME})", text)
            found += [named[ty] for ty in types if ty in named]
        if len(found) > 1:
            raise ValueError(f"{name} has more than one extension set")
        if found:
            sets[name] = objects(found[0])
    return sets


def of_bindings(text):
    """The extension set that the decoder of each type notes, by the name of the type."""
    names = re.findall(r"AsnType for (\w+)[^{]*\{\s*const NAME: &'static str =\s*\"([^\"]+)\"", text)
    names = dict(names)
    sets = {}
    for of in text.split("impl<'a> Decode<'a> for ")[1:]:
        name = names[re.match(r"\w+", of)[0]]
        call = r"\.(?:extension_container|choice_extension)\(\s*Self::NAME,\s*&\[(.*?)\],?\s*\)"
        for noted in re.findall(call, of, re.S):
            ie = r"\(\s*(\d+),\s*\"([^\"]+)\",\s*oxirush_aper::Criticality::(\w+),?\s*\)"
            ies = [(int(id), ie, of.lower()) for id, ie, of in re.findall(ie, noted)]
            if sets.setdefault(name, ies) != ies:
                raise ValueError(f"{name}: inconsistent extension sets")
    return sets, names


# These counts cover TS 38.413 V19.4.0 and TS 36.413 V19.2.0. Update on a release change.
# Procedure codes, messages, IE assignments, transfers, extension containers, extensions.
EXPECTED = {"ngap": (87, 144, 818, 7, 469, 229), "s1ap": (68, 101, 622, 0, 175, 98)}
DIRECTIONS = {"INITIATING MESSAGE": "InitiatingMessage", "SUCCESSFUL OUTCOME": "SuccessfulOutcome",
              "UNSUCCESSFUL OUTCOME": "UnsuccessfulOutcome"}


def assigned(text, ids):
    objects = re.findall(rf"\{{\s*ID\s+({NAME})\s+CRITICALITY\s+(\w+)\b[^{{}}]*?\bPRESENCE\s+(\w+)", text)
    if len(objects) != text.count("PRESENCE") or len(objects) != text.count("CRITICALITY"):
        raise ValueError("unreadable object in ASN.1 set")
    return [(int(ids[name]), criticality, presence) for name, criticality, presence in objects]


def message_tables(asn):
    codes = dict(re.findall(rf"\b(id-{NAME})\s+ProcedureCode\s*::=\s*(\d+)", asn))
    ids = dict(re.findall(rf"\b(id-{NAME})\s+Protocol(?:IE-|Extension)ID\s*::=\s*(\d+)", asn))
    definitions_by_name = definitions(asn)
    containers, extensions = {}, {}
    for name, definition in definitions_by_name.items():
        linked = re.search(rf"\bProtocolIE-Container\s*{SET}", definition)
        if linked:
            containers[name] = assigned(definitions_by_name[linked[1]], ids)
        linked = re.search(rf"\bProtocolExtensionContainer\s*{SET}", definition)
        if linked:
            extensions[name] = assigned(definitions_by_name[linked[1]], ids)
    messages = {}
    sent = set()
    for block in re.findall(r"(?m)^\s*[a-z][\w-]*\s+[A-Z0-9]+-ELEMENTARY-PROCEDURE\s*::=\s*\{([^}]*)\}", asn):
        code = int(codes[re.search(rf"\bPROCEDURE\s+CODE\s+({NAME})", block)[1]])
        criticality = re.search(r"\bCRITICALITY\s+(\w+)", block)[1]
        for label, direction in DIRECTIONS.items():
            first, second = label.split()
            found = re.search(rf"\b{first}\s+{second}\s+({NAME})", block)
            if found:
                name = found[1]
                sent.add(name)
                rows = containers.get(name)
                if rows is None and "PrivateIE-Container" not in definitions_by_name[name]:
                    raise ValueError(f"{name} has no IE container")
                if (code, direction) in messages:
                    raise ValueError(f"duplicate {code} {direction}")
                messages[code, direction] = name, criticality, rows
    transfers = {name: fields for name, fields in containers.items() if name not in sent}
    counts = (len(codes), len(messages), sum(len(rows or []) for _, _, rows in messages.values()),
              len(transfers), len(extensions), sum(map(len, extensions.values())))
    return messages, transfers, extensions, counts


def table(text):
    if text is None:
        return None
    entries = []
    for row in text.split(", ") if text else ():
        match = re.fullmatch(r"(\d+) (\w+) (\w+)", row)
        if not match:
            raise ValueError("unreadable generated object set")
        entries.append((int(match[1]), match[2], match[3]))
    return entries


def generated_tables(registry, inspection, names):
    def binding(rust, asn):
        if names.get(rust) != asn:
            raise ValueError(f"{rust} does not name {asn}")

    def insert(rows, key, value):
        if key in rows:
            raise ValueError(f"duplicate generated {key}")
        rows[key] = value

    messages = {}
    for code, criticality, body in re.findall(r"(?m)^\s*(\d+) \w+ (\w+) \{ ([^{}]*) \}", registry):
        for row in re.finditer(r'(\w+) (\w+) "([^"]+)"(?: \[([^\]]*)\])?;', body):
            binding(row[2], row[3])
            insert(messages, (int(code), row[1]), (row[3], criticality, table(row[4])))
    transfers = {}
    for asn, rust, fields in re.findall(r'(?m)^\s*"([^"]+)" (\w+) \[([^\]]*)\];', registry):
        binding(rust, asn)
        insert(transfers, asn, table(fields))
    block = inspection.split("__extension_sets! {", 1)[1].split("}", 1)[0]
    extensions = {}
    for rust, fields in re.findall(r'(?m)^\s*"([^"]+)" \[([^\]]*)\];', block):
        insert(extensions, names[rust], table(fields))
    return messages, transfers, extensions


def main():
    protocol = sys.argv[1]
    files = sorted(pathlib.Path(protocol).glob("*.asn"))
    asn = re.sub(r"--.*", "", "\n".join(file.read_text() for file in files))
    expected = of_asn1(asn)
    messages, transfers, extensions, counts = message_tables(asn)
    if not expected or not messages:
        raise ValueError(f"no messages or extension sets for {protocol}")
    if protocol in EXPECTED and counts != EXPECTED[protocol]:
        raise ValueError(f"{protocol}: expected {EXPECTED[protocol]}, found {counts}")
    found, names = of_bindings(pathlib.Path(f"src/{protocol}.rs").read_text())
    actual = generated_tables(pathlib.Path("src/registry.rs").read_text(),
                              pathlib.Path("src/inspect_registry.rs").read_text(), names)
    for label, wanted, seen in zip(("message", "transfer", "extension"),
                                   (messages, transfers, extensions), actual):
        if seen != wanted:
            wrong = [key for key in sorted({*wanted, *seen}) if wanted.get(key) != seen.get(key)]
            raise ValueError(f"{protocol}: incorrect {label} sets {wrong}")
    procedures, messages, objects, transfers, containers, fields = counts
    print(f"{protocol}: {procedures} procedures, {messages} messages, {objects} message IEs, "
          f"{transfers} transfer sets, {containers} extension containers, {fields} assigned extensions")
    wrong = [name for name in sorted({*expected, *found}) if expected.get(name) != found.get(name)]
    for name in wrong:
        print(f"{name}: the ASN.1 has {expected.get(name)}, the bindings {found.get(name)}")
    print(f"{protocol}: {len(expected)} types with extensions, {len(wrong)} wrong")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
