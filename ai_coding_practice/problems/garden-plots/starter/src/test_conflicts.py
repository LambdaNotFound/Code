import unittest

from garden import load_garden
from planning import conflicts


class ConflictsTest(unittest.TestCase):
    def setUp(self):
        self.garden = load_garden("data/small_garden.txt")

    def test_unfinished_plan(self):
        self.assertEqual(conflicts(self.garden, {"a1": "beans", "a3": "peas"}), [])

    def test_one_pair(self):
        plan = {"b2": "peas", "b1": "peas", "a1": "kale"}
        self.assertEqual(conflicts(self.garden, plan), [("b1", "b2")])
