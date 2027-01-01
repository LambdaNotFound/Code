import signal
import time
import unittest

from desert import load_desert
from drive import fewest_steps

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


class ScaleTest(unittest.TestCase):
    def check(self, name, tank, steps):
        desert = load_desert(f"data/{name}.txt")
        label = f"{name}, tank of {tank}"
        self.assertEqual(timed(label, fewest_steps, desert, tank), steps)

    def test_salt_flats(self):
        self.check("salt_flats", 5000, 337)

    def test_dunes(self):
        self.check("dunes", 70, None)
