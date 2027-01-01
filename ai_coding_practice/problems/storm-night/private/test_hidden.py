import random
import unittest

from cables import cable
from outage import after_each_cut, powered


def slow_powered(cables):
    reached = {"h0"}
    while True:
        more = {h for c in cables if reached & set(c) for h in c} - reached
        if not more:
            return reached
        reached |= more


class HiddenTest(unittest.TestCase):
    def test_random_storms(self):
        rng = random.Random(3)
        for _ in range(400):
            houses = [f"h{i}" for i in range(rng.randint(2, 9))]
            cables = sorted({cable(*rng.sample(houses, 2)) for _ in range(rng.randint(1, 14))})
            self.assertEqual(powered(cables), slow_powered(cables))
            cuts = [rng.choice(cables) for _ in range(rng.randint(1, 12))]
            wanted = [len(slow_powered(set(cables) - set(cuts[: i + 1]))) for i in range(len(cuts))]
            self.assertEqual(after_each_cut(cables, cuts), wanted, (cables, cuts))

    def test_inputs_are_left_alone(self):
        cables, cuts = [("h0", "h1"), ("h1", "h2")], [("h0", "h1")]
        after_each_cut(cables, cuts)
        self.assertEqual((len(cables), len(cuts)), (2, 1))
