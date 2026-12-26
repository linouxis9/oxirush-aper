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
    """Keep both observations even when the per-call difference is unavailable."""
    # The second run adds a warm-up and three timed loops of this many calls.
    raw = result["counters"] = {"calls": 4 * iterations}
    first, second = {}, {}
    try:
        first = measure(iterations)
        second = measure(2 * iterations)
    except (subprocess.CalledProcessError, RuntimeError, OSError) as error:
        print(f"perf: {error}", file=sys.stderr)
    for name in COUNTERS:
        raw[name] = [first.get(name), second.get(name)]
        value = per_call(raw, name)
        if value is not None:
            result[name] = value


def per_call(raw, name):
    """Return no estimate when a count is missing or fails to increase."""
    low, high = raw.get(name, (None, None))
    calls = raw.get("calls", 0)
    if low is not None and high is not None and high > low > 0 and calls > 0:
        return (high - low) / calls
    return None


def summary(runs):
    """Report each median only when the measurement is available in every round."""
    figures = {}
    for name in runs[0]:
        if name == "counters":
            continue
        if name in COUNTERS:
            values = [per_call(run.get("counters", {}), name) for run in runs]
        else:
            values = [run.get(name) for run in runs]
        if all(isinstance(value, (int, float)) for value in values):
            figures[name] = statistics.median(values) if min(values) != max(values) else values[0]
    figures["low"] = min(run["ns"] for run in runs)
    figures["high"] = max(run["ns"] for run in runs)
    return figures
