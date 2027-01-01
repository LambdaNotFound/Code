import unittest

from checklist import load_lines
from correct import correct_log


class CorrectLogTest(unittest.TestCase):
    def test_small_log(self):
        names = load_lines("data/small_checklist.txt")
        fixed = correct_log(load_lines("data/small_log.txt"), names)
        self.assertEqual(fixed, names)

    def test_tie_goes_to_the_first_in_the_alphabet(self):
        self.assertEqual(correct_log(["wan"], ["swan", "wand", "ban"]), ["ban"])

    def test_empty_log(self):
        self.assertEqual(correct_log([], ["swan"]), [])
