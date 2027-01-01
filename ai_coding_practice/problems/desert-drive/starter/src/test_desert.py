import unittest

from desert import load_desert


class DesertTest(unittest.TestCase):
    def setUp(self):
        self.desert = load_desert("data/small_map.txt")

    def test_finds_start_and_goal(self):
        self.assertEqual(self.desert.start, (0, 0))
        self.assertEqual(self.desert.goal, (1, 7))

    def test_rocks_and_edges_are_left_out(self):
        self.assertEqual(self.desert.neighbours((0, 0)), [(1, 0), (0, 1)])

    def test_far_side_of_the_map(self):
        self.assertEqual(self.desert.neighbours((0, 6)), [(1, 6), (0, 5), (0, 7)])
