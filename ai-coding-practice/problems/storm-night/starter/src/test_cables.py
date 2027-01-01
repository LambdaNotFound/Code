import unittest

from cables import cable, load_cables


class CablesTest(unittest.TestCase):
    def test_reads_every_cable(self):
        self.assertEqual(len(load_cables("data/small_district.txt")), 7)

    def test_either_house_can_come_first(self):
        self.assertEqual(cable("h7", "h3"), cable("h3", "h7"))

    def test_every_cut_is_a_known_cable(self):
        cables = load_cables("data/small_district.txt")
        for cut in load_cables("data/small_storm.txt"):
            self.assertIn(cut, cables)
