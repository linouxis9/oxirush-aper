"""Controls for the shared Wireshark comparison. No external program is required."""

import collections
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import compare


class Comparison(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.output = self.root / "out"
        self.corpus = self.root / "corpus.tsv"
        self.mapping = self.root / "mapping.tsv"
        self.mapping.write_text("")
        self.corpus.write_text("0102030405060708\n")
        self.reading = json.dumps({"octets": "0102030405060708"}) + "\n"
        self.args = ["compare", "--protocol", "ngap", "--corpus", str(self.corpus),
                     "--mapping", str(self.mapping), "--output", str(self.output), "--crate", "-"]

    def run_comparison(self, version=compare.PINNED, count=1):
        output = io.StringIO()
        source = io.StringIO(self.reading)
        difference = {"where": "/sample", "what": "value", "wireshark": "sentinel", "crate": "sentinel"}
        result = {"octets": "0102030405060708", "class": "differs", "ies": 1,
                  "differences": [difference], "experts": ["sentinel"], "check": ["sentinel"]}
        seen = collections.Counter({("(pdu)", "ngap.sample", "compared"): count})
        with (
            contextlib.redirect_stderr(output), contextlib.redirect_stdout(output),
            patch.object(compare.sys, "argv", self.args),
            patch.object(compare.sys, "stdin", source),
            patch.object(compare.subprocess, "check_output", return_value=version + "\n"),
            patch.object(compare, "dissect", return_value=[None]),
            patch.object(compare, "compare_one", return_value=(result, seen)),
        ):
            try:
                status = compare.main()
            except SystemExit as failure:
                status = failure.code
        self.assertEqual(source.read(), "")
        return status, output.getvalue()

    def test_coverage_counts_comparisons_and_excludes_containers(self):
        field = compare.Node(compare.ET.fromstring('<field name="ngap.sample" show="2" />'))
        coverage = collections.Counter()
        with patch.object(compare, "field_types", return_value={"ngap.sample": "FT_UINT32"}):
            for value in ({"member": "a"}, [0, 1], 2):
                compare.compare_named("ngap", compare.Mapping(self.mapping), coverage, self.fail,
                                      "ie", {"sample": [field]}, {"sample": [value]})
        self.assertEqual(coverage[("(pdu)", "ngap.sample", "compared")], 2)

    def test_requires_the_pinned_version_unless_explicitly_overridden(self):
        status, text = self.run_comparison(version="different")
        self.assertNotEqual(status, 0)
        self.assertIn(compare.PINNED, text)
        self.assertIn("--any-tshark", text)
        self.args.append("--any-tshark")
        _, text = self.run_comparison(version="different")
        self.assertIn("field values compared", text)

    def test_requires_rows(self):
        self.corpus.write_text("# empty\n")
        self.reading = ""
        status, text = self.run_comparison()
        self.assertNotEqual(status, 0)
        self.assertIn("no PDUs", text)

    def test_requires_field_comparisons(self):
        status, text = self.run_comparison(count=0)
        self.assertNotEqual(status, 0)
        self.assertIn("no field values compared", text)

    def test_failures_show_coverage_and_positions_without_values(self):
        status, text = self.run_comparison(count=2)
        self.assertEqual(status, 1)
        self.assertIn("row 1", text)
        self.assertIn("/sample", text)
        report = json.loads((self.output / "report.json").read_text())
        self.assertEqual((report["ies"], report["fields"]), (1, 2))
        for output in [text, *(file.read_text() for file in self.output.iterdir())]:
            self.assertNotIn("0102030405060708", output)
            self.assertNotIn("sentinel", output)


if __name__ == "__main__":
    unittest.main()
