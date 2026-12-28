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

"""Results shared by the value and PDU comparison programs."""

import math
import statistics
import subprocess
import sys

COUNTERS = ("cycles", "instructions")


def counts(stderr):
    """Read the hardware counters from perf stat -x, output."""
    found = {}
    for line in stderr.splitlines():
        fields = line.split(",")
        if len(fields) > 2 and fields[2] in COUNTERS:
            try:
                value = float(fields[0])
            except ValueError:
                continue
            if math.isfinite(value):
                found[fields[2]] = value
    return found


def record(result, iterations, measure):
    """Add the counters of one call: a run of twice the calls, minus a run."""
    try:
        first = measure(iterations)
        second = measure(2 * iterations)
    except (subprocess.CalledProcessError, RuntimeError, OSError) as error:
        print(f"perf: {error}", file=sys.stderr)
        return
    for name in COUNTERS:
        difference = second.get(name, 0) - first.get(name, math.inf)
        if difference > 0:
            # The second run adds a warm-up and three timed loops of this many calls.
            result[name] = difference / (4 * iterations)


def summary(runs):
    """The median of each figure that every round has, and the range of the times."""
    figures = {name: statistics.median(run[name] for run in runs)
               for name in runs[0] if all(name in run for run in runs)}
    times = [run["ns"] for run in runs]
    return figures | {"low": min(times), "high": max(times)}
