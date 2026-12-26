#!/usr/bin/env python3
"""Compare the extension sets of the ASN.1 with those that the bindings give to `check()`.

    python3 ../oxirush-aper/protocols/tests/extension_sets.py ngap

Run it from the directory of the crate, with the name of its protocol and with the ASN.1
modules where `build/asn1.sha256` lists them. It reads the ASN.1 by itself, and takes
nothing from the generator. For each SEQUENCE and each CHOICE with an extension container,
the bindings must have the IEs of its set, with their criticalities.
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


def of_asn1(files):
    """The extension set of each type of the modules, by the name of the type."""
    asn = "\n".join(file.read_text() for file in files)
    asn = re.sub(r"--.*", "", asn)
    ids = re.findall(rf"\bid-({NAME})\s+Protocol(?:IE-|Extension)ID\s*::=\s*(\d+)", asn)
    ids = dict(ids)
    defined = definitions(asn)

    def objects(name):
        found = re.findall(rf"\{{\s*ID\s+id-({NAME})\s+CRITICALITY\s+(\w+)", defined[name])
        assert len(found) == defined[name].count("CRITICALITY"), name
        return {(int(ids[ie]), ie, criticality) for ie, criticality in found}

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
        assert len(found) < 2, f"{name} has more than one extension set"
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
            ies = {(int(id), ie, of.lower()) for id, ie, of in re.findall(ie, noted)}
            assert sets.setdefault(name, ies) == ies, name
    return sets


def main():
    protocol = sys.argv[1]
    files = sorted(pathlib.Path(protocol).glob("*.asn"))
    expected = of_asn1(files)
    assert expected, f"no ASN.1 in {protocol}/"
    found = of_bindings(pathlib.Path(f"src/{protocol}.rs").read_text())
    wrong = [name for name in sorted({*expected, *found}) if expected.get(name) != found.get(name)]
    for name in wrong:
        print(f"{name}: the ASN.1 has {expected.get(name)}, the bindings {found.get(name)}")
    print(f"{protocol}: {len(expected)} types with extensions, {len(wrong)} wrong")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
