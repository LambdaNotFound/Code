import signal
import time
import unittest

from receipts import count_pairs, load_receipts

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


class SpeedTest(unittest.TestCase):
    def test_small(self):
        self.assertEqual(count_pairs([300, 700, 300, 500], 1000), 2)
        self.assertEqual(count_pairs([500, 500, 500], 1000), 3)
        self.assertEqual(count_pairs([500], 1000), 0)

    def test_market(self):
        amounts = load_receipts("data/market.txt")
        self.assertEqual(timed("market", count_pairs, amounts, 500000), 485)

    def test_kiosk(self):
        amounts = load_receipts("data/kiosk.txt")
        self.assertEqual(timed("kiosk", count_pairs, amounts, 1000), 191607883)
