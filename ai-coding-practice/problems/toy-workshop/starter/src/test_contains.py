import unittest

from orders import contains

CATALOGUE = {"a": {"b": 1}, "b": {"c": 2}, "c": {"d": 1}, "x": {"y": 1}}


class ContainsTest(unittest.TestCase):
    def test_direct_part(self):
        self.assertTrue(contains(CATALOGUE, "a", "b"))

    def test_part_of_a_part(self):
        self.assertTrue(contains(CATALOGUE, "a", "c"))

    def test_deep_inside(self):
        self.assertTrue(contains(CATALOGUE, "a", "d"))

    def test_not_in_there(self):
        self.assertFalse(contains(CATALOGUE, "a", "y"))
