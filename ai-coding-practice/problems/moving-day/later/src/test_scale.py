import signal
import time
import unittest

from boxes import load_boxes
from loading import is_safe, load_vans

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
    def check(self, move, fewest):
        boxes = load_boxes(f"data/{move}.txt")
        vans = timed(f"{move}, {len(boxes)} boxes", load_vans, boxes, 1000)
        self.assertTrue(is_safe(vans, 1000))
        loaded = sorted(box.name for van in vans for box in van)
        self.assertEqual(loaded, sorted(box.name for box in boxes))
        self.assertEqual(len(vans), fewest)

    def test_office_move(self):
        self.check("office_move", 125)

    def test_flat_move(self):
        self.check("flat_move", 9)
