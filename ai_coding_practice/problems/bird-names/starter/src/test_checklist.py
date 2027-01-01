import unittest

from checklist import load_lines


class LoadLinesTest(unittest.TestCase):
    def setUp(self):
        self.names = load_lines("data/small_checklist.txt")

    def test_reads_lower_case(self):
        self.assertIn("grey heron", self.names)

    def test_reads_every_line(self):
        self.assertEqual(len(self.names), 7)
