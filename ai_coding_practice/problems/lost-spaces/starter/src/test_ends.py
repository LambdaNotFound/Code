import unittest

from message import word_ends


class WordEndsTest(unittest.TestCase):
    def test_short_and_long_word(self):
        self.assertEqual(word_ends("tonights", 0, {"to", "ton", "tonight"}), [2, 3, 7])

    def test_from_the_middle(self):
        self.assertEqual(word_ends("seaboats", 3, {"sea", "boat", "a"}), [7])

    def test_word_at_the_end(self):
        self.assertEqual(word_ends("aboat", 1, {"boat"}), [5])
