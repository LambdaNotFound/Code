import signal
import time
import unittest

from leader import leaders, load_game

LIMIT_SECONDS = 1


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


class SpeedTest(unittest.TestCase):
    def check(self, name):
        points, results = load_game(f"data/{name}.txt")
        shown = timed(name, leaders, points, results)
        self.assertEqual(len(shown), len(results))
        for index, (player, change) in enumerate(results):
            points[player] += change
            if index % 1000 == 7:
                self.assertEqual(shown[index], min(points, key=lambda name: (-points[name], name)))

    def test_small(self):
        results = [("bo", 3), ("al", 3), ("al", -1), ("cy", 9), ("cy", -9)]
        self.assertEqual(leaders({"al": 0, "bo": 0, "cy": 0}, results), ["bo", "al", "bo", "cy", "bo"])

    def test_calm(self):
        self.check("calm")

    def test_wild(self):
        self.check("wild")
