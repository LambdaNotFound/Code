import signal
import time
import unittest

from cables import load_cables
from outage import after_each_cut, powered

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
    def check(self, name):
        cables = load_cables(f"data/{name}_district.txt")
        cuts = load_cables(f"data/{name}_storm.txt")
        label = f"{name}, {len(cables)} cables, {len(cuts)} reports"
        counts = timed(label, after_each_cut, cables, cuts)
        self.assertEqual(len(counts), len(cuts))
        for index in range(0, len(cuts), len(cuts) // 12):
            standing = set(cables) - set(cuts[: index + 1])
            self.assertEqual(counts[index], len(powered(standing)), f"report {index}")

    def test_coast(self):
        self.check("coast")

    def test_valley(self):
        self.check("valley")
