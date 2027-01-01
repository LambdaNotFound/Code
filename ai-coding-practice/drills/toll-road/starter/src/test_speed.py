import signal
import time
import unittest

from tolls import load_log, trip_costs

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
    def check(self, name):
        prices, log = load_log(f"data/{name}.txt")
        costs = timed(name, trip_costs, prices, log)
        trips = 0
        for kind, first, second in log:
            if kind == "set":
                prices[first] = second
                continue
            if trips % 1000 == 7:
                self.assertEqual(costs[trips], sum(prices[first:second]))
            trips += 1
        self.assertEqual(len(costs), trips)

    def test_small(self):
        log = [("trip", 0, 3), ("set", 1, 9), ("trip", 0, 3), ("trip", 1, 2), ("trip", 2, 2)]
        self.assertEqual(trip_costs([1, 2, 3], log), [6, 13, 9, 0])

    def test_quiet_day(self):
        self.check("quiet_day")

    def test_road_works(self):
        self.check("road_works")
