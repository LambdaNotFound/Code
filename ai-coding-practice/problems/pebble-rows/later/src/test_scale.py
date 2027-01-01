import signal
import time
import unittest

import random

from board import moves, play
from player import winning_move

LIMIT_SECONDS = 5


def too_slow(signum, frame):
    raise TimeoutError(f"took longer than {LIMIT_SECONDS} seconds")


def timed(label, function, *args):
    """Call function, and stop it at the limit."""
    signal.signal(signal.SIGALRM, too_slow)
    signal.alarm(LIMIT_SECONDS)
    started = time.time()
    try:
        return function(*args)
    finally:
        signal.alarm(0)
        print(f"{label}: {time.time() - started:.2f} s")


def load_game(name):
    with open(f"data/{name}.txt") as source:
        return [int(length) for length in source.read().split()]


def play_to_the_end(board, rng):
    """The computer moves first. Return True when it takes the last pebble."""
    while True:
        move = winning_move(board)
        if move is None:
            return False
        board = play(board, move)
        if not board:
            return True
        board = play(board, rng.choice(moves(board)))


class ScaleTest(unittest.TestCase):
    def check(self, name):
        board = load_game(name)
        label = f"{name}, {len(board)} rows, {sum(board)} pebbles"
        self.assertTrue(timed(label, play_to_the_end, board, random.Random(1)))

    def test_long_rows(self):
        self.check("long_rows")

    def test_many_rows(self):
        self.check("many_rows")
