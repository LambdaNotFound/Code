import signal
import time
import unittest

from message import split_message
from words import load_message, load_words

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
    def load(self, name):
        return load_message(f"data/{name}_message.txt"), load_words(f"data/{name}_words.txt")

    def test_humming(self):
        text, words = self.load("humming")
        label = f"humming, {len(text)} letters"
        self.assertIsNone(timed(label, split_message, text, words))

    def test_night_shift(self):
        text, words = self.load("night_shift")
        label = f"night_shift, {len(text)} letters"
        split = timed(label, split_message, text, words)
        self.assertEqual("".join(split), text)
        self.assertTrue(set(split) <= words)
        self.assertEqual(len(split), 5200)
