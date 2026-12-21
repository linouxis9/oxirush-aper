#!/usr/bin/env python3
# OxiRush
# Copyright 2025-2026 Valentin D'Emmanuele
#
# Licensed under the Apache License, Version 2.0 (the "License"); you may not use this
# file except in compliance with the License. You may obtain a copy of the License at
# http://www.apache.org/licenses/LICENSE-2.0. Unless required by applicable law or agreed
# to in writing, software distributed under the License is distributed on an "AS IS"
# BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the
# License for the specific language governing permissions and limitations under the
# License.

"""The comparison of the README: the crate and other implementations of its protocol,
each decoding and encoding the PDUs of benches/compare/pdus.tsv of the crate.

    python3 ../oxirush-aper/protocols/benches/compare/compare.py [--work DIR] [--core N]
        [--perf COMMAND] [--rounds N] [--continue]

Run it from the root of the repository of the crate, oxirush-ngap or oxirush-s1ap, with
oxirush-aper beside it. It fetches each other implementation at the
version that is pinned here, builds it in the work directory (benches/compare/work by
default, which git ignores), and prints the table of the README and those of
benches/README.md, which it also writes to results.md in the work directory, with every
figure in results.json:

- the crate, and rasn 0.30.0 in the bindings of rasn/ (rasn-compiler 0.16);
- hampi 0.7.2, its asn1-compiler on the ASN.1 of the specification, which
  build/extract_asn1.py takes out of the archive of 3GPP;
- the asn1c code of Open5GS v2.8.0, built with meson from its repository;
- the ngap package v1.2.0 of free5GC, for NGAP (free5GC has no S1AP);
- pycrate 0.8.1, in a virtual environment.

It needs cargo, git, curl, a C compiler, meson, ninja and the libraries that Open5GS is
built with, Go 1.26 for free5GC, and Python 3 with venv. Every operation of every
implementation runs once a round, in turns, --rounds rounds (10 by default), so that a
busy moment of the machine falls on all of them: a figure is the median of the rounds,
results.json has the lowest and the highest time beside it, and a ratio is given only
where the times of the two do not overlap and their medians are more than 10 % apart.
Each run of an operation is on one core (--core, 2 by default). --rounds 0 builds the
programs and measures nothing; --continue builds nothing, and adds its rounds to those
of results.json. --perf is the command for the cycles and the instructions: `perf` by
default, or `sudo -n perf` where perf_event_paranoid keeps them from a user, in which
case the program runs as the user again under perf. The other implementations are not
copied into the repository: Open5GS is under the AGPL.
"""

import argparse
import json
import os
import pathlib
import re
import shutil
import statistics
import subprocess
import sys

# The programs that the two protocols share are beside this file, and the crate is the
# directory that the script is run from, with its PDUs and, for NGAP, the program of
# free5GC.
HERE = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path.cwd()
OWN = ROOT / "benches" / "compare"
OPEN5GS = "v2.8.0"
PYCRATE = "0.8.1"
ARCHIVES = {
    "ngap": "https://www.3gpp.org/ftp/Specs/archive/38_series/38.413/38413-j40.zip",
    "s1ap": "https://www.3gpp.org/ftp/Specs/archive/36_series/36.413/36413-j20.zip",
}
# Each codec, with what it is called in the tables.
NAMES = {
    "ours": "this crate",
    "rasn": "rasn 0.30",
    "hampi": "hampi 0.7.2",
    "asn1c": "asn1c (Open5GS 2.8.0)",
    "free5gc": "free5GC ngap 1.2.0",
    "pycrate": "pycrate 0.8.1",
}


def setup(command, cwd=ROOT, env=None, capture=False):
    """Run a command of the setup, which stops the comparison when it fails."""
    print("+", " ".join(str(part) for part in command), file=sys.stderr)
    done = subprocess.run(command, cwd=cwd, env=env, check=True, text=True,
                          stdout=subprocess.PIPE if capture else None)
    return done.stdout


class Codec:
    """An implementation that compare.py runs: the command of one operation."""

    def __init__(self, name, command, operations, env=None):
        self.name, self.command, self.operations, self.env = name, command, operations, env

    def argv(self, operation, iterations, octets):
        return [*self.command, operation, str(iterations), octets]


def codecs_of(work, protocol, build):
    """The codecs, by name. With `build`, each implementation is fetched and built."""
    def run(*command, **options):
        return setup(*command, **options) if build else None

    target = work / "target"
    environment = dict(os.environ, CARGO_TARGET_DIR=str(target))
    run(["cargo", "build", "--release", "--manifest-path", "benches/Cargo.toml",
         "--bin", "compare"], env=environment)
    compare = str(target / "release" / "compare")
    codecs = {
        "ours": Codec("ours", [compare, "ours"], ["envelope", "decode", "encode"]),
        "rasn": Codec("rasn", [compare, "rasn"], ["decode", "encode"]),
    }

    # hampi, on the ASN.1 of the archive of the specification.
    archive = work / pathlib.Path(ARCHIVES[protocol]).name
    if not archive.exists():
        run(["curl", "-sS", "--fail", "-A", "Mozilla/5.0", "-o", str(archive),
             ARCHIVES[protocol]])
    run([sys.executable, str(HERE.parent.parent / "build" / "extract_asn1.py"), str(archive)])
    hampi = work / f"target-hampi-{protocol}"
    environment = dict(os.environ, CARGO_TARGET_DIR=str(hampi), PROTOCOL=protocol,
                       ASN1=str(ROOT / protocol))
    run(["cargo", "build", "--release", "--manifest-path",
         str(HERE / "hampi" / "Cargo.toml")], env=environment)
    codecs["hampi"] = Codec("hampi", [str(hampi / "release" / "oxirush-compare-hampi")],
                            ["decode", "encode"])

    # The asn1c code of Open5GS, at its tag.
    source = work / "open5gs"
    if not source.exists():
        run(["git", "clone", "--quiet", "--depth", "1", "--branch", OPEN5GS,
             "https://github.com/open5gs/open5gs", str(source)])
    described = run(["git", "-C", str(source), "describe", "--tags"], capture=True)
    assert not build or described.strip() == OPEN5GS, f"{source} is not {OPEN5GS}"
    built = source / "build"
    if not built.exists():
        run(["meson", "setup", "--buildtype=release", str(built)], cwd=source)
    run(["meson", "compile", "-C", str(built), f"ogsasn1c-{protocol}"], cwd=source)
    program = work / f"asn1c-{protocol}"
    includes = [source / "lib" / "asn1c" / protocol, source / "lib" / "asn1c" / "common",
                source / "lib" / "asn1c" / "util", source / "lib" / "core", source / "lib",
                built / "lib" / "core", built / "lib", built]
    libraries = [built / "lib" / "asn1c" / protocol, built / "lib" / "asn1c" / "common",
                 built / "lib" / "asn1c" / "util", built / "lib" / "core"]
    run(["cc", "-O2", f"-DPROTOCOL_{protocol.upper()}", str(HERE / "asn1c.c"),
         *[f"-I{path}" for path in includes], *[f"-L{path}" for path in libraries],
         f"-logsasn1c-{protocol}", "-logsasn1c-util", "-logsasn1c-common", "-logscore",
         "-o", str(program)])
    path = ":".join(str(path) for path in libraries)
    codecs["asn1c"] = Codec("asn1c", [str(program)], ["decode", "encode"],
                            env=dict(os.environ, LD_LIBRARY_PATH=path))

    # The ngap package of free5GC, at the version of go.mod.
    if protocol == "ngap":
        program = work / "free5gc"
        run(["go", "build", "-buildvcs=false", "-o", str(program), "."],
            cwd=OWN / "free5gc")
        codecs["free5gc"] = Codec("free5gc", [str(program)], ["decode", "encode"])

    # pycrate, in a virtual environment.
    venv = work / "venv"
    if not venv.exists():
        run([sys.executable, "-m", "venv", str(venv)])
    run([str(venv / "bin" / "pip"), "install", "--quiet", f"pycrate=={PYCRATE}"])
    codecs["pycrate"] = Codec("pycrate", [str(venv / "bin" / "python"), "-I",
                                          str(HERE / "pycrate.py"), protocol],
                              ["decode", "encode"])
    return codecs


def measure(codec, operation, octets, core, perf, iterations=None):
    """The figures of one operation of a codec on one PDU: a call in ns, cycles and
    instructions, the allocations and the octets that it asks for, and the most memory
    that the program holds."""
    def once(iterations, counted):
        argv = codec.argv(operation, iterations, octets)
        argv = ["taskset", "-c", str(core), *argv]
        if counted:
            # As the user again where perf runs as root, which sudo runs without the
            # variables of the environment that the program needs.
            if perf[0] == "sudo":
                variables = [f"{key}={value}" for key, value in (codec.env or {}).items()
                             if key == "LD_LIBRARY_PATH"]
                argv = ["setpriv", f"--reuid={os.getuid()}", f"--regid={os.getgid()}",
                        "--clear-groups", "env", *variables, *argv]
            argv = [*perf, "stat", "-x,", "-e", "cycles,instructions", "--", *argv]
        done = subprocess.run(argv, env=codec.env, text=True, capture_output=True)
        if done.returncode != 0:
            raise RuntimeError(f"{codec.name} {operation}: {done.stderr.strip()[-400:]}")
        stdout, stderr = done.stdout, done.stderr
        figures = json.loads(stdout.strip().splitlines()[-1])
        counts = {}
        for line in stderr.splitlines():
            fields = line.split(",")
            if len(fields) > 2 and fields[2] in ("cycles", "instructions"):
                counts[fields[2]] = float(fields[0]) if fields[0][:1].isdigit() else None
        return figures, counts

    # About a fifth of a second for each of the four times that a program runs the call.
    if iterations is None:
        probe, _ = once(100, False)
        return max(100, int(2e8 / max(probe["ns"], 1.0)))
    result, _ = once(iterations, False)
    if perf:
        try:
            _, first = once(iterations, True)
            _, second = once(2 * iterations, True)
            # The second run makes four times the iterations more calls.
            for name in ("cycles", "instructions"):
                if first.get(name) is not None and second.get(name) is not None:
                    result[name] = (second[name] - first[name]) / (4 * iterations)
        except (RuntimeError, OSError) as error:
            print(f"perf: {error}", file=sys.stderr)
    return result


def summary(runs):
    """The median of each figure of the rounds, and the lowest and highest time."""
    figures = {}
    for name in runs[0]:
        values = [run[name] for run in runs if name in run]
        if len(set(values)) == 1:
            figures[name] = values[0]
        elif len(values) == len(runs) and all(isinstance(v, (int, float)) for v in values):
            figures[name] = statistics.median(values)
    figures["low"], figures["high"] = min(r["ns"] for r in runs), max(r["ns"] for r in runs)
    return figures


def apart(theirs, ours):
    """Whether two times differ: by more than 10 %, and in every round."""
    ratio = theirs["ns"] / ours["ns"]
    return not 0.9 <= ratio <= 1.1 and (theirs["low"] > ours["high"] or theirs["high"] < ours["low"])


def factor(value):
    """A ratio with two digits, or with none after the point from 10."""
    if value < 10:
        return f"{value:.1f}"
    if value < 100:
        return f"{value:.0f}"
    size = 10 ** (len(str(int(value))) - 2)
    return f"{round(value / size) * size:,}"


def slower(theirs, ours):
    """How much slower or faster `theirs` is than `ours`."""
    if not apart(theirs, ours):
        return "about the same"
    ratio = theirs["ns"] / ours["ns"]
    return f"{factor(ratio)}× slower" if ratio > 1 else f"{factor(1 / ratio)}× faster"


def table(header, rows):
    return ["| " + " | ".join(header) + " |", "|" + "---|" * len(header),
            *("| " + " | ".join(row) + " |" for row in rows), ""]


def tables(pdus, results, codecs):
    """The table of the README, then those of benches/README.md, in Markdown."""
    others = [name for name in NAMES if name in codecs and name != "ours"]
    title = {name: f"{name} ({len(octets) // 2})" for name, octets in pdus}

    def times(codec, operation):
        return [results[name][codec][operation] for name, _ in pdus]

    def span(ns):
        return f"{min(ns):,.0f} to {max(ns):,.0f} ns"

    def spread(codec, operation):
        pairs = list(zip(times(codec, operation), times("ours", operation)))
        ratios = [theirs["ns"] / ours["ns"] for theirs, ours in pairs]
        if not all(apart(*pair) for pair in pairs) or min(ratios) < 1 < max(ratios):
            return "; ".join(slower(*pair) for pair in pairs)
        way, ratios = ("slower", ratios) if min(ratios) > 1 else ("faster", [1 / r for r in ratios])
        low, high = factor(min(ratios)), factor(max(ratios))
        return f"{low if low == high else f'{low}–{high}'}× {way}"

    lines = table(["Codec, on six common PDUs", "Decoding, every IE as its type", "Encoding"], [
        ["This crate", *(span([figures["ns"] for figures in times("ours", operation)])
                         for operation in ("decode", "encode"))],
        *([NAMES[codec], spread(codec, "decode"), spread(codec, "encode")] for codec in others)])
    for operation, gerund in (("decode", "Decoding"), ("encode", "Encoding")):
        envelope = ["this crate, the envelope alone"] if operation == "decode" else []
        lines += [f"{gerund}, ns per call:", ""]
        lines += table(["PDU (octets)", *envelope, *(NAMES[name] for name in ["ours", *others])], [
            [title[name], *(f"{results[name]['ours']['envelope']['ns']:,.0f}" for _ in envelope),
             *(f"{results[name][codec][operation]['ns']:,.0f}" for codec in ["ours", *others])]
            for name, _ in pdus])
        lines += ["How much slower each other implementation is than this crate, "
                  f"{gerund.lower()}:", ""]
        lines += table(["PDU (octets)", *(NAMES[name] for name in others)], [
            [title[name], *(slower(results[name][codec][operation], results[name]["ours"][operation])
                            for codec in others)] for name, _ in pdus])
    for name, _ in pdus:
        lines += [f"Every figure for {title[name]}, per call:", ""]
        rows = []
        for operation in ("decode", "encode"):
            of = [results[name][codec][operation] for codec in ["ours", *others]]
            rows.append([f"{operation} ns", *(f"{figures['ns']:,.0f}" for figures in of)])
            rows.append([f"{operation} ns, lowest to highest",
                         *(f"{figures['low']:,.0f}–{figures['high']:,.0f}" for figures in of)])
            for key, what in (("cycles", "cycles"), ("instructions", "instructions"),
                              ("allocations", "allocations"), ("bytes", "octets allocated")):
                rows.append([f"{operation} {what}", *(f"{figures[key]:,.0f}" if figures.get(key)
                                                      is not None else "" for figures in of)])
        rows.append(["most memory held, KiB",
                     *(f"{results[name][codec]['decode'].get('held', 0):,.0f}" for codec in ["ours", *others])])
        lines += table(["", *(NAMES[codec] for codec in ["ours", *others])], rows)
    return "\n".join(lines)


def load():
    """The load average of the last minute."""
    return pathlib.Path("/proc/loadavg").read_text().split()[0]


def machine():
    """The model of the processor."""
    for line in pathlib.Path("/proc/cpuinfo").read_text().splitlines():
        if line.startswith(("model name", "Model")):
            return line.split(":", 1)[1].strip()
    return os.uname().machine


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--work", default=str(OWN / "work"))
    arguments.add_argument("--core", type=int, default=2)
    arguments.add_argument("--perf", default="perf",
                           help="the perf command, or '' for none")
    arguments.add_argument("--rounds", type=int, default=10)
    arguments.add_argument("--continue", dest="more", action="store_true",
                           help="build nothing, and add the rounds to those of results.json")
    arguments = arguments.parse_args()
    manifest = (ROOT / "Cargo.toml").read_text()
    protocol = re.search(r'^name = "oxirush-(\w+)"', manifest, re.M).group(1)
    work = pathlib.Path(arguments.work)
    work.mkdir(parents=True, exist_ok=True)
    perf = arguments.perf.split()
    if perf and shutil.which(perf[-1]) is None:
        perf = []
    pdus = [line.split("\t") for line in (OWN / "pdus.tsv").read_text().splitlines()
            if line and not line.startswith("#")]
    codecs = codecs_of(work, protocol, not arguments.more)
    if not arguments.rounds:
        return
    kept = work / "results.json"
    done = json.loads(kept.read_text()) if arguments.more and kept.exists() else {}
    runs = {tuple(key.split("/")): figures for key, figures in done.get("runs", {}).items()}
    calls = {tuple(key.split("/")): number for key, number in done.get("calls", {}).items()}
    loads = [*done.get("loads", []), load()]
    octets_of = dict(pdus)
    for name, octets in pdus:
        for codec in codecs.values():
            for operation in codec.operations:
                if (name, codec.name, operation) not in calls:
                    calls[(name, codec.name, operation)] = measure(
                        codec, operation, octets, arguments.core, perf)
    for _ in range(arguments.rounds):
        for key, iterations in calls.items():
            name, codec, operation = key
            figures = measure(codecs[codec], operation, octets_of[name], arguments.core,
                              perf, iterations)
            runs.setdefault(key, []).append(figures)
            print(f"{name} {codec} {operation}: {figures}", file=sys.stderr)
    loads.append(load())
    results = {name: {} for name, _ in pdus}
    for (name, codec, operation), figures in runs.items():
        results[name].setdefault(codec, {})[operation] = summary(figures)
    kept.write_text(json.dumps({
        "results": results, "runs": {"/".join(key): figures for key, figures in runs.items()},
        "calls": {"/".join(key): number for key, number in calls.items()}, "loads": loads}, indent=1))
    rounds = min(len(figures) for figures in runs.values())
    text = tables(pdus, results, codecs)
    text += (f"\nOn {machine()}, core {arguments.core}, {rounds} rounds, with a load "
             f"average of {min(loads, key=float)} to {max(loads, key=float)}.\n")
    (work / "results.md").write_text(text)
    print(text)


main()
