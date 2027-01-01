import signal
import time
import unittest

from letters import largest_group, load_lines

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
    def test_small(self):
        self.assertEqual(largest_group(["tone", "note", "ten", "eton", "net"]), 3)
        self.assertEqual(largest_group(["aab", "abb"]), 1)
        self.assertEqual(largest_group([]), 0)

    def test_tiles(self):
        self.assertEqual(timed("tiles", largest_group, load_lines("data/tiles.txt")), 41)

    def test_scrolls(self):
        self.assertEqual(timed("scrolls", largest_group, load_lines("data/scrolls.txt")), 23)
