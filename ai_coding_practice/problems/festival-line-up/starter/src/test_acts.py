import unittest

from acts import load_acts


class LoadActsTest(unittest.TestCase):
    def setUp(self):
        self.acts = load_acts("data/small_sheet.txt")

    def test_reads_every_act_in_order(self):
        names = [act.name for act in self.acts]
        self.assertEqual(len(names), 6)
        self.assertEqual(names[0], "Night Ferry")

    def test_reads_fans_as_numbers(self):
        self.assertEqual(self.acts[2].fans, 610)

    def test_reads_member_names(self):
        self.assertEqual(self.acts[2].members, {"Bo", "Cleo", "Eli"})
