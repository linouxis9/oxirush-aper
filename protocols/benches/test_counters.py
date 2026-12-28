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

    def test_the_difference_of_two_runs_is_the_figure_of_a_call(self):
        for measure, arguments, summary in self.cases():
            with patch("subprocess.run", side_effect=[results("", ""), results(20, 40), results(60, 120)]):
                run = measure(*arguments)
            self.assertEqual((run["cycles"], run["instructions"]), (1, 2))
            combined = summary([run, {"ns": 22.3, "instructions": 4}])
            self.assertEqual(combined, {"ns": 22, "low": 21.7, "high": 22.3, "instructions": 3})

    def test_a_counter_that_does_not_increase_is_left_out(self):
        for measure, arguments, _ in self.cases():
            for longer in (70, 80, "<not counted>"):
                with self.subTest(arguments=arguments, longer=longer):
                    calls = [results("", ""), results(80, 90), results(longer, 150)]
                    with patch("subprocess.run", side_effect=calls):
                        run = measure(*arguments)
                    self.assertEqual(run, {"ns": 21.7, "allocations": 0, "instructions": 1.5})

    def test_missing_counter_process(self):
        for measure, arguments, _ in self.cases():
            with patch("subprocess.run", side_effect=[results("", ""), results(10, 20), OSError("no perf")]):
                run = measure(*arguments)
            self.assertEqual(run, {"ns": 21.7, "allocations": 0})
