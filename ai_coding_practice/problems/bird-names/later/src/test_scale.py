import signal
import time
import unittest

from checklist import load_lines
from correct import correct_log
from spelling import distance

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
    def check(self, log):
        names = load_lines("data/long_checklist.txt")
        entries = load_lines(f"data/{log}.txt")
        fixed = timed(f"{log}, {len(entries)} entries", correct_log, entries, names)
        self.assertEqual(len(fixed), len(entries))
        for entry, name in list(zip(entries, fixed))[:: len(entries) // 8]:
            steps = distance(entry, name)
            best = min((distance(entry, other), other) for other in names)
            self.assertEqual((steps, name), best)

    def test_ferry_log(self):
        self.check("ferry_log")

    def test_marsh_log(self):
        self.check("marsh_log")
