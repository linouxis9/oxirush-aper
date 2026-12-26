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

"""Counter tests for both comparison programs, with no external commands."""

import pathlib
import runpy
import subprocess
import unittest
from unittest.mock import patch

HERE = pathlib.Path(__file__).resolve().parent


def results(cycles, instructions):
    data = f"{cycles},,cycles,\n{instructions},,instructions,\n"
    return subprocess.CompletedProcess([], 0, '{"ns": 21.7, "allocations": 0}', data)


class TestCounters(unittest.TestCase):
    def cases(self):
        for program in (HERE.parent.parent / "benches/compare.py", HERE / "compare/compare.py"):
            script = runpy.run_path(str(program))
            if "Codec" in script:
                codec = script["Codec"]("ours", ["codec"], ["decode"])
                arguments = (codec, "decode", "00", 1, ["perf"], 10)
            else:
                arguments = ("codec", "aper", "decode", "value", 10, 1, ["perf"])
            yield script["measure"], arguments, script["summary"]

    def test_invalid_difference(self):
        for measure, arguments, summary in self.cases():
            for longer in (70, 80, "<not counted>"):
                with self.subTest(arguments=arguments, longer=longer):
                    calls = [results("", ""), results(80, 90), results(longer, 150)]
                    with patch("subprocess.run", side_effect=calls):
                        run = measure(*arguments)
                    self.assertNotIn("cycles", run)
                    self.assertEqual(run["counters"]["cycles"], [80, longer if isinstance(longer, int) else None])
                    self.assertEqual(run["counters"]["calls"], 40)
                    self.assertEqual(summary([run]), {"ns": 21.7, "low": 21.7, "high": 21.7,
                                                      "allocations": 0, "instructions": 1.5})

    def test_incomplete_rounds(self):
        for measure, arguments, summary in self.cases():
            with patch("subprocess.run", side_effect=[results("", ""), results(20, 40), results(60, 120)]):
                run = measure(*arguments)
            self.assertEqual(summary([run])["cycles"], 1)
            broken = {"cycles": 1, "counters": {"cycles": [40, 20], "calls": 20}}
            for stale in ({"cycles": -2}, {}, {"cycles": 1}, broken):
                with self.subTest(arguments=arguments, stale=stale):
                    combined = summary([run, {"ns": 22.3, **stale}])
                    self.assertNotIn("cycles", combined)
                    self.assertEqual(combined["ns"], 22)

    def test_missing_counter_process(self):
        for measure, arguments, summary in self.cases():
            with self.subTest(arguments=arguments):
                with patch("subprocess.run", side_effect=[results("", ""), results(10, 20), OSError("no perf")]):
                    run = measure(*arguments)
                self.assertEqual(run["counters"]["instructions"], [20, None])
                self.assertNotIn("instructions", summary([run]))
                self.assertEqual(run["ns"], 21.7)
