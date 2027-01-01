import random
import unittest

from message import split_message


def fewest(text, words):
    """Try every set of cuts."""
    if not text:
        return 0
    counts = []
    for cuts in range(2 ** (len(text) - 1)):
        pieces, piece = [], text[0]
        for i, letter in enumerate(text[1:]):
            if cuts >> i & 1:
                pieces.append(piece)
                piece = ""
            piece += letter
        pieces.append(piece)
        if all(p in words for p in pieces):
            counts.append(len(pieces))
    return min(counts, default=None)


class HiddenTest(unittest.TestCase):
    def test_random_messages(self):
        rng = random.Random(6)
        word = lambda: "".join(rng.choice("ab") for _ in range(rng.randint(1, 4)))
        for _ in range(250):
            words = {word() for _ in range(rng.randint(1, 6))}
            text = "".join(rng.choice("ab") for _ in range(rng.randint(0, 9)))
            split = split_message(text, words)
            best = fewest(text, words)
            if best is None:
                self.assertIsNone(split, (text, words))
            else:
                self.assertEqual(("".join(split), len(split)), (text, best), (text, words))
                self.assertTrue(set(split) <= words)

    def test_no_words(self):
        self.assertIsNone(split_message("a", set()))
        self.assertEqual(split_message("", set()), [])
