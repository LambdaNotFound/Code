import unittest

from boxes import Box, load_boxes
from loading import is_safe, load_vans


class LoadVansTest(unittest.TestCase):
    def check(self, boxes, capacity, fewest):
        vans = load_vans(boxes, capacity)
        self.assertTrue(is_safe(vans, capacity))
        loaded = sorted(box.name for van in vans for box in van)
        self.assertEqual(loaded, sorted(box.name for box in boxes))
        self.assertEqual(len([van for van in vans if van]), fewest)

    def test_small_move(self):
        self.check(load_boxes("data/small_move.txt"), 1000, 2)

    def test_three_and_three(self):
        weights = [45, 35, 35, 30, 30, 25]
        self.check([Box(str(i), w) for i, w in enumerate(weights)], 100, 2)

    def test_nothing_to_move(self):
        self.assertEqual(load_vans([], 1000), [])
