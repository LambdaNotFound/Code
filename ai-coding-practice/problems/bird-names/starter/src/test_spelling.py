import unittest

from spelling import distance


class DistanceTest(unittest.TestCase):
    def test_same_word(self):
        self.assertEqual(distance("owl", "owl"), 0)

    def test_replaced_letter(self):
        self.assertEqual(distance("gray", "grey"), 1)

    def test_extra_letter(self):
        self.assertEqual(distance("swann", "swan"), 1)

    def test_missing_letters(self):
        self.assertEqual(distance("hern", "heron"), 1)
        self.assertEqual(distance("", "owl"), 3)
