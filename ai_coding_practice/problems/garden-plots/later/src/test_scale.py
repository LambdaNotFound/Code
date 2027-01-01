import signal
import time
import unittest

from garden import load_garden
from planning import conflicts, plan_crops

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
    def plan(self, name):
        garden = load_garden(f"data/{name}.txt")
        label = f"{name}, {len(garden.choices)} plots"
        return garden, timed(label, plan_crops, garden)

    def test_park(self):
        garden, plan = self.plan("park")
        self.assertIsNotNone(plan)
        self.assertEqual(set(plan), set(garden.choices))
        self.assertTrue(all(plan[plot] in garden.choices[plot] for plot in plan))
        self.assertEqual(conflicts(garden, plan), [])

    def test_back_yards(self):
        self.assertIsNone(self.plan("back_yards")[1])
