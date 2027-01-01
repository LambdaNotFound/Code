import unittest

from board import moves


class MovesTest(unittest.TestCase):
    def test_row_of_two(self):
        self.assertEqual(set(moves([2])), {(0, 0, 1), (0, 1, 1), (0, 0, 2)})

    def test_row_of_one(self):
        self.assertEqual(moves([1]), [(0, 0, 1)])

    def test_two_rows(self):
        self.assertEqual(len(moves([3, 1])), 6)

    def test_empty_board(self):
        self.assertEqual(moves([]), [])
