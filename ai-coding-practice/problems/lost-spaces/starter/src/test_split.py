import unittest

from message import split_message
from words import load_message, load_words


class SplitMessageTest(unittest.TestCase):
    def test_small_message(self):
        words = load_words("data/small_words.txt")
        split = split_message(load_message("data/small_message.txt"), words)
        self.assertEqual(" ".join(split), "send a boat to the north pier tonight")

    def test_longest_first_is_not_always_right(self):
        words = {"star", "start", "tides", "ides", "i", "d", "e", "s"}
        self.assertEqual(split_message("startides", words), ["star", "tides"])

    def test_no_split(self):
        self.assertIsNone(split_message("boatx", {"boat"}))

    def test_empty_message(self):
        self.assertEqual(split_message("", {"boat"}), [])
