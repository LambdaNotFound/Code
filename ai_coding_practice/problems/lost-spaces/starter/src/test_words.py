import unittest

from words import load_message, load_words


class WordsTest(unittest.TestCase):
    def test_reads_every_line(self):
        words = load_words("data/small_words.txt")
        self.assertEqual(len(words), 15)
        self.assertIn("boat", words)

    def test_message_is_lower_case(self):
        self.assertTrue(load_message("data/small_message.txt").startswith("send"))
