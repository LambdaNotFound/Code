import itertools
import random
import unittest

from garden import Garden
from planning import conflicts, plan_crops


class HiddenTest(unittest.TestCase):
    def test_random_gardens(self):
        rng = random.Random(5)
        for _ in range(300):
            garden = Garden()
            plots = [f"p{i}" for i in range(rng.randint(1, 6))]
            for plot in plots:
                garden.add_plot(plot, rng.sample(["beans", "kale", "peas"], rng.randint(1, 3)))
            pairs = [p for p in itertools.combinations(plots, 2) if rng.random() < 0.5]
            for pair in pairs:
                garden.connect(*pair)
            before = {plot: sorted(crops) for plot, crops in garden.choices.items()}
            possible = any(
                all(crops[plots.index(a)] != crops[plots.index(b)] for a, b in pairs)
                for crops in itertools.product(*(before[p] for p in plots))
            )
            plan = plan_crops(garden)
            self.assertEqual(before, {p: sorted(c) for p, c in garden.choices.items()})
            self.assertEqual(plan is not None, possible, (before, pairs))
            if plan is not None:
                self.assertEqual(set(plan), set(plots))
                self.assertTrue(all(plan[p] in before[p] for p in plots))
                self.assertTrue(all(plan[a] != plan[b] for a, b in pairs))

    def test_conflicts_are_listed_once(self):
        garden = Garden()
        for plot in ("x", "y"):
            garden.add_plot(plot, ["kale"])
        garden.connect("x", "y")
        self.assertEqual(conflicts(garden, {"y": "kale", "x": "kale"}), [("x", "y")])
