import unittest

from board import play


class PlayTest(unittest.TestCase):
    def test_one_from_the_end(self):
        self.assertEqual(play([4], (0, 0, 1)), [3])

    def test_one_from_the_middle(self):
        self.assertEqual(play([5, 2], (0, 1, 1)), [1, 3, 2])

    def test_two_from_the_middle(self):
        self.assertEqual(play([6], (0, 1, 2)), [1, 3])

    def test_last_pebble(self):
        self.assertEqual(play([1], (0, 0, 1)), [])
