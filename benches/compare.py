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

"""The comparison with rasn: the crate and the derive of rasn 0.30, each decoding
and encoding five values of NGAP with the same types (`src/bin/compare.rs`).

    python3 benches/compare.py [--core N] [--perf COMMAND] [--rounds N] [--continue]

Run it from the root of the repository. It builds `compare` in benches/target, runs each
operation on one core (--core, 2 by default), with --perf for the cycles and the
instructions: `perf` by default, or `sudo -n perf` where perf_event_paranoid keeps them
from a user, in which case the program runs as the user again under perf. Each operation
of the two crates runs once a round, in turns, --rounds rounds (10 by default), so that a
busy moment of the machine falls on both: a figure is the median of the rounds, with the
lowest and the highest time, and the ratio of the times is given only where the two
spreads do not overlap. It prints the table of the README and those of
benches/README.md. --rounds 0 builds the program and measures nothing; --continue builds
nothing, and adds its rounds to those of the runs before it.
"""

import argparse
import json
import os
import pathlib
import shutil
import statistics
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
RASN = "rasn 0.30"


def once(program, codec, operation, value, iterations, core, perf):
    """One run of `compare`: its figures, and the cycles and instructions of perf."""
    argv = ["taskset", "-c", str(core), str(program), codec, operation, value,
            str(iterations)]
    if perf:
        if perf[0] == "sudo":
            argv = ["setpriv", f"--reuid={os.getuid()}", f"--regid={os.getgid()}",
                    "--clear-groups", *argv]
        argv = [*perf, "stat", "-x,", "-e", "cycles,instructions", "--", *argv]
    done = subprocess.run(argv, text=True, capture_output=True, check=True)
    counts = {}
    for line in done.stderr.splitlines():
        fields = line.split(",")
        if len(fields) > 2 and fields[2] in ("cycles", "instructions"):
            counts[fields[2]] = float(fields[0]) if fields[0][:1].isdigit() else None
    return json.loads(done.stdout.strip().splitlines()[-1]), counts


def iterations_of(program, codec, operation, value, core):
    """The calls of a run of about 0.2 s."""
    probe, _ = once(program, codec, operation, value, 1000, core, [])
    return max(1000, int(2e8 / max(probe["ns"], 1.0)))


def measure(program, codec, operation, value, iterations, core, perf):
    figures, _ = once(program, codec, operation, value, iterations, core, [])
    if perf:
        _, first = once(program, codec, operation, value, iterations, core, perf)
        _, second = once(program, codec, operation, value, 2 * iterations, core, perf)
        # The second run makes four times the iterations more calls.
        for name in ("cycles", "instructions"):
            if first.get(name) is not None and second.get(name) is not None:
                figures[name] = (second[name] - first[name]) / (4 * iterations)
    return figures


def summary(runs):
    """The median of each figure of the rounds, and the lowest and highest time."""
    figures = {}
    for name in runs[0]:
        values = [run[name] for run in runs if name in run]
        if len(set(values)) == 1:
            figures[name] = values[0]
        elif len(values) == len(runs) and all(isinstance(v, (int, float)) for v in values):
            figures[name] = statistics.median(values)
        else:
            figures[name] = runs[0][name]
    figures["low"], figures["high"] = min(r["ns"] for r in runs), max(r["ns"] for r in runs)
    return figures


def load():
    """The load average of the last minute."""
    return pathlib.Path("/proc/loadavg").read_text().split()[0]


def machine():
    """The model of the processor."""
    for line in pathlib.Path("/proc/cpuinfo").read_text().splitlines():
        if line.startswith(("model name", "Model")):
            return line.split(":", 1)[1].strip()
    return os.uname().machine


def factor(value):
    """A ratio with two digits, or with none after the point from 10."""
    return f"{value:.1f}" if value < 10 else f"{value:.0f}"


def slower(theirs, ours):
    """How much slower or faster `theirs` is, where the medians differ by more than 10 %
    and the times of the rounds do not overlap."""
    ratio = theirs["ns"] / ours["ns"]
    apart = theirs["low"] > ours["high"] or theirs["high"] < ours["low"]
    if not apart or 0.9 <= ratio <= 1.1:
        return "about the same"
    return f"{factor(ratio)}× slower" if ratio > 1 else f"{factor(1 / ratio)}× faster"


def table(header, rows):
    return ["| " + " | ".join(header) + " |", "|" + "---|" * len(header),
            *("| " + " | ".join(row) + " |" for row in rows), ""]


def tables(results):
    """The table of the README, then those of benches/README.md, in Markdown."""
    title = {value: f"{value} ({figures['octets']})" for value, figures in results.items()}
    pairs = {(value, operation): (figures[operation]["aper"], figures[operation]["rasn"])
             for value, figures in results.items() for operation in ("decode", "encode")}

    def short(value, operation):
        ours, theirs = pairs[(value, operation)]
        return [f"{ours['ns']:.0f} ns", slower(theirs, ours)]

    def timed(value, operation):
        ours, theirs = pairs[(value, operation)]
        return [*(f"{codec['ns']:.0f} ns ({codec['low']:.0f} to {codec['high']:.0f})"
                  for codec in (ours, theirs)), slower(theirs, ours)]

    def counted(figures):
        count = figures["allocations"]
        return [*(f"{figures[key]:,.0f}" if key in figures else "" for key in ("cycles", "instructions")),
                f"{count} ({figures['bytes']:,} octets)" if count else "0"]

    lines = table(["Value (octets)", "Decoding", RASN, "Encoding", RASN],
                  [[title[value], *short(value, "decode"), *short(value, "encode")] for value in results])
    lines += ["The time of one call, the median of the rounds and their range:", ""]
    lines += table(["Value (octets)", "Decoding", RASN, "rasn", "Encoding", RASN, "rasn"],
                   [[title[value], *timed(value, "decode"), *timed(value, "encode")] for value in results])
    for operation, gerund in (("decode", "Decoding"), ("encode", "Encoding")):
        lines += [f"{gerund}, one call:", ""]
        lines += table(["Value (octets)", "Cycles", "Instructions", "Allocations", "rasn: cycles",
                        "rasn: instructions", "rasn: allocations"],
                       [[title[value], *counted(pairs[(value, operation)][0]),
                         *counted(pairs[(value, operation)][1])] for value in results])
    return "\n".join(lines)


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--core", type=int, default=2)
    arguments.add_argument("--perf", default="perf", help="the perf command, or ''")
    arguments.add_argument("--rounds", type=int, default=10)
    arguments.add_argument("--continue", dest="more", action="store_true",
                           help="build nothing, and add the rounds to those of results.json")
    arguments = arguments.parse_args()
    perf = arguments.perf.split()
    if perf and shutil.which(perf[-1]) is None:
        perf = []
    target = os.environ.get("CARGO_TARGET_DIR", str(HERE / "target"))
    if not arguments.more:
        subprocess.run(["cargo", "build", "--release", "--manifest-path",
                        str(HERE / "Cargo.toml"), "--bin", "compare"], check=True,
                       env=dict(os.environ, CARGO_TARGET_DIR=target))
    program = pathlib.Path(target) / "release" / "compare"
    listed = subprocess.run([str(program), "list"], text=True, capture_output=True,
                            check=True).stdout
    values = [line.split("\t") for line in listed.splitlines()]
    kept = pathlib.Path(target) / "results.json"
    done = json.loads(kept.read_text()) if arguments.more and kept.exists() else {}
    calls = {(value, operation, codec): iterations_of(program, codec, operation, value, arguments.core)
             for value, _ in values for operation in ("decode", "encode") for codec in ("aper", "rasn")}
    runs = {key: done.get("runs", {}).get("/".join(key), []) for key in calls}
    loads = [*done.get("loads", []), load()]
    for _ in range(arguments.rounds):
        for key, iterations in calls.items():
            value, operation, codec = key
            runs[key].append(measure(program, codec, operation, value, iterations, arguments.core, perf))
    loads.append(load())
    kept.write_text(json.dumps({"runs": {"/".join(key): runs[key] for key in runs}, "loads": loads}))
    if not all(runs.values()):
        return
    results = {}
    for value, octets in values:
        results[value] = {"octets": len(octets) // 2}
        for operation in ("decode", "encode"):
            results[value][operation] = {codec: summary(runs[(value, operation, codec)])
                                         for codec in ("aper", "rasn")}
    print(tables(results))
    rounds = min(len(figures) for figures in runs.values())
    print(f"On {machine()}, core {arguments.core}, {rounds} rounds, with a load average of "
          f"{min(loads, key=float)} to {max(loads, key=float)}.")


main()
