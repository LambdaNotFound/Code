import unittest

from desert import Desert, load_desert
from drive import fewest_steps


class FewestStepsTest(unittest.TestCase):
    def setUp(self):
        self.desert = load_desert("data/small_map.txt")

    def test_plenty_of_water(self):
        self.assertEqual(fewest_steps(self.desert, 20), 10)

    def test_detour_to_the_well(self):
        self.assertEqual(fewest_steps(Desert(["S..G", ".##.", "W..."]), 2), None)
        self.assertEqual(fewest_steps(Desert(["S.....G", "..W####"]), 5), 8)

    def test_back_past_the_start(self):
        self.assertEqual(fewest_steps(Desert([".WS....WG"]), 5), 6)
        self.assertEqual(fewest_steps(Desert(["#W#####", "#S...W.", "#####.G"]), 4), 6)

    def test_too_small_a_tank(self):
        self.assertIsNone(fewest_steps(self.desert, 2))
