import random
import unittest

from boxes import Box, load_boxes
from loading import is_safe, load_vans


def fewest_by_hand(weights, capacity):
    """Tries every way to split the boxes."""
    best = [len(weights)]

    def go(index, loads):
        if len(loads) >= best[0] and index < len(weights):
            return
        if index == len(weights):
            best[0] = min(best[0], len(loads))
            return
        for van in range(len(loads)):
            if loads[van] + weights[index] <= capacity:
                go(index + 1, loads[:van] + [loads[van] + weights[index]] + loads[van + 1 :])
        go(index + 1, loads + [weights[index]])

    go(0, [])
    return best[0]


class HiddenTest(unittest.TestCase):
    def test_weights_add_up(self):
        self.assertEqual(sum(box.weight for box in load_boxes("data/small_move.txt")), 2000)

    def test_exactly_full_is_safe_but_more_is_not(self):
        self.assertTrue(is_safe([[Box("a", 10)]], 10))
        self.assertFalse(is_safe([[Box("a", 11)]], 10))

    def test_random_small_moves(self):
        rng = random.Random(5)
        for _ in range(200):
            weights = [rng.randint(1, 10) for _ in range(rng.randint(1, 8))]
            boxes = [Box(str(i), w) for i, w in enumerate(weights)]
            vans = [van for van in load_vans(boxes, 12) if van]
            self.assertTrue(is_safe(vans, 12))
            self.assertEqual(sorted(box.name for van in vans for box in van), sorted(box.name for box in boxes))
            self.assertEqual(len(vans), fewest_by_hand(weights, 12), weights)
