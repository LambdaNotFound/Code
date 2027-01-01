import unittest

from garden import Garden, load_garden
from planning import conflicts, plan_crops


class PlanCropsTest(unittest.TestCase):
    def check(self, garden):
        plan = plan_crops(garden)
        self.assertEqual(set(plan), set(garden.choices))
        for plot, crop in plan.items():
            self.assertIn(crop, garden.choices[plot])
        self.assertEqual(conflicts(garden, plan), [])

    def test_small_garden(self):
        self.check(load_garden("data/small_garden.txt"))

    def test_no_plan(self):
        garden = Garden()
        for plot in ("a", "b", "c"):
            garden.add_plot(plot, ["beans", "kale"])
        for first, second in (("a", "b"), ("b", "c"), ("a", "c")):
            garden.connect(first, second)
        self.assertIsNone(plan_crops(garden))

    def test_empty_garden(self):
        self.assertEqual(plan_crops(Garden()), {})
