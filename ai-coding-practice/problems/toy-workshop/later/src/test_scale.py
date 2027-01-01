import signal
import time
import unittest

from catalogue import load_catalogue
from orders import shopping_list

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
    def order(self, toy, count):
        catalogue = load_catalogue(f"data/{toy}_catalogue.txt")
        label = f"{toy}, {len(catalogue)} things to build"
        return timed(label, shopping_list, catalogue, toy, count)

    def test_robot(self):
        order = self.order("robot", 3)
        self.assertEqual(len(order), 56)
        self.assertEqual(sum(order.values()), 3907578769327143534740607400797399003)

    def test_train(self):
        order = self.order("train", 2)
        self.assertEqual(len(order), 20002)
        self.assertEqual(order["wheel"], 80008)
        self.assertEqual(order["bolt19999"], 8)
