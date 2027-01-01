import unittest

from board import moves, play
from player import winning_move


class WinningMoveTest(unittest.TestCase):
    def test_take_the_last_pebbles(self):
        self.assertEqual(winning_move([2]), (0, 0, 2))

    def test_lost_boards(self):
        self.assertIsNone(winning_move([]))
        self.assertIsNone(winning_move([2, 2]))
        self.assertIsNone(winning_move([1, 2, 3]))

    def test_leaves_a_lost_board(self):
        for board in ([3], [1, 2, 4], [4, 3]):
            move = winning_move(board)
            self.assertIn(move, moves(board))
            self.assertIsNone(winning_move(play(board, move)))
