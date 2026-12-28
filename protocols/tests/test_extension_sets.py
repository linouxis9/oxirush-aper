"""Controls for the independent object-set comparison."""

from pathlib import Path
import re
import unittest

import extension_sets as check

TOY = Path(__file__).resolve().parents[1] / "toy"


class Tables(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        files = sorted((TOY / "toy").glob("*.asn"))
        cls.asn = re.sub(r"--.*", "", "\n".join(file.read_text() for file in files))
        cls.registry = (TOY / "src/registry.rs").read_text()
        bindings = (TOY / "src/toy.rs").read_text()
        cls.names, cls.noted = check.names_of(bindings), check.of_bindings(bindings)

    def generated(self, registry):
        return check.generated_tables(registry, self.names)

    def test_definitions_and_assignments(self):
        messages, transfers, extensions, counts = check.message_tables(self.asn)
        self.assertEqual(counts, (6, 9, 35, 1, 18, 5))
        self.assertEqual({self.names[rust] for rust in self.noted}, set(extensions))
        self.assertEqual(self.generated(self.registry), (messages, transfers, extensions))

        reordered = self.registry.replace("10 reject mandatory, 11 reject mandatory",
                                          "11 reject mandatory, 10 reject mandatory", 1)
        self.assertNotEqual(self.generated(reordered)[0], messages)

    def test_wrong_message_binding(self):
        wrong = self.registry.replace('SetupRequest "SetupRequest"', 'SetupResponse "SetupRequest"')
        with self.assertRaises(ValueError):
            self.generated(wrong)

    def test_repeated_empty_set(self):
        empty = re.search(r'(?m)^\s*"\w+" \w+ \[\];$', self.registry)[0]
        repeated = self.registry.replace(empty, empty + "\n" + empty, 1)
        with self.assertRaises(ValueError):
            self.generated(repeated)

    def test_unreadable_object(self):
        with self.assertRaises(ValueError):
            check.assigned("{ ID id-Field CRITICALITY reject TYPE Example }", {"id-Field": 1})
