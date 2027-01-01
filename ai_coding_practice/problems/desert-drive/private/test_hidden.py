import random
import unittest

from desert import Desert
from drive import fewest_steps


def by_layers(desert, tank):
    """Every (cell, water) pair reachable in 0, 1, 2... steps."""
    layer, seen, steps = {(desert.start, tank)}, set(), 0
    while layer:
        if any(cell == desert.goal for cell, _ in layer):
            return steps
        seen |= layer
        layer = {
            (there, tank if desert.is_well(there) else water - 1)
            for cell, water in layer
            if water
            for there in desert.neighbours(cell)
        } - seen
        steps += 1
    return None


class HiddenTest(unittest.TestCase):
    def test_wide_and_tall_maps(self):
        self.assertEqual(Desert(["S...G"]).neighbours((0, 3)), [(0, 2), (0, 4)])
        self.assertEqual(Desert(["S", ".", "G"]).neighbours((2, 0)), [(1, 0)])

    def test_random_maps(self):
        rng = random.Random(8)
        for _ in range(400):
            height, width = rng.randint(1, 6), rng.randint(2, 7)
            cells = [rng.choice("...#W" if rng.random() < 0.6 else "...#") for _ in range(height * width)]
            start, goal = rng.sample(range(height * width), 2)
            cells[start], cells[goal] = "S", "G"
            rows = ["".join(cells[i * width : (i + 1) * width]) for i in range(height)]
            tank = rng.randint(1, 7)
            self.assertEqual(fewest_steps(Desert(rows), tank), by_layers(Desert(rows), tank), (rows, tank))

    def test_second_visit_with_more_water(self):
        self.assertEqual(fewest_steps(Desert(["WS....G"]), 5), 5)
        self.assertEqual(fewest_steps(Desert(["#W#####", "S......", "#####.G"]), 7), 7)
