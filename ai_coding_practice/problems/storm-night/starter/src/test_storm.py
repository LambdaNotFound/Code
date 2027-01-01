import unittest

from cables import load_cables
from outage import after_each_cut


class AfterEachCutTest(unittest.TestCase):
    def test_small_storm(self):
        cables = load_cables("data/small_district.txt")
        cuts = load_cables("data/small_storm.txt")
        self.assertEqual(after_each_cut(cables, cuts), [7, 6, 2, 2, 1])

    def test_reported_twice(self):
        cables = [("h0", "h1"), ("h1", "h2")]
        cuts = [("h1", "h2"), ("h0", "h1"), ("h1", "h2")]
        self.assertEqual(after_each_cut(cables, cuts), [2, 1, 1])

    def test_quiet_night(self):
        self.assertEqual(after_each_cut([("h0", "h1")], []), [])
