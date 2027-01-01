import signal
import time
import unittest

from acts import load_acts
from lineup import best_lineup, is_playable, total_fans

LIMIT_SECONDS = 5


def too_slow(signum, frame):
    raise TimeoutError(f"best_lineup took longer than {LIMIT_SECONDS} seconds")


class ScaleTest(unittest.TestCase):
    def check(self, sheet, fans):
        acts = load_acts(sheet)
        signal.signal(signal.SIGALRM, too_slow)
        signal.alarm(LIMIT_SECONDS)
        started = time.time()
        try:
            lineup = best_lineup(acts)
        finally:
            signal.alarm(0)
        print(f"{sheet}: {len(acts)} acts in {time.time() - started:.2f} s")
        self.assertTrue(is_playable(lineup))
        self.assertEqual(total_fans(lineup), fans)

    def test_village_sheet(self):
        self.check("data/village_sheet.txt", 2949)

    def test_city_sheet(self):
        self.check("data/city_sheet.txt", 11028)
