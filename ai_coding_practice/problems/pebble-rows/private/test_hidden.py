import random
import unittest

from board import moves, play
from player import winning_move

known = {}


def can_win(board):
    board = tuple(sorted(board))
    if board not in known:
        after = []
        for i, length in enumerate(board):
            for a in range(length):
                for b in range(length - a):
                    if length - a - b in (1, 2):
                        after.append(board[:i] + board[i + 1 :] + tuple(x for x in (a, b) if x))
        known[board] = any(not can_win(b) for b in after)
    return known[board]


class HiddenTest(unittest.TestCase):
    def test_every_small_board(self):
        boards = [[a, b, c] for a in range(1, 9) for b in range(a + 1) for c in range(b + 1) if a + b + c < 9]
        rng = random.Random(2)
        for board in boards:
            board = [length for length in board if length]
            rng.shuffle(board)
            before = list(board)
            move = winning_move(board)
            self.assertEqual(board, before)
            if can_win(board):
                self.assertIn(move, moves(board))
                self.assertFalse(can_win(play(board, move)), (board, move))
            else:
                self.assertIsNone(move, board)
