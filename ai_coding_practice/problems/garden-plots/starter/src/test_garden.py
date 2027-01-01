import unittest

from garden import load_garden


class GardenTest(unittest.TestCase):
    def setUp(self):
        self.garden = load_garden("data/small_garden.txt")

    def test_reads_choices(self):
        self.assertEqual(self.garden.choices["a2"], ["beans", "kale"])
        self.assertEqual(self.garden.choices["b2"], ["peas"])

    def test_touching_goes_both_ways(self):
        self.assertEqual(self.garden.neighbours["a2"], {"a1", "a3", "b2"})

    def test_one_gardener_changes_their_mind(self):
        self.garden.rule_out("a1", "kale")
        self.assertEqual(self.garden.choices["a1"], ["beans"])
        self.assertEqual(self.garden.choices["a2"], ["beans", "kale"])
