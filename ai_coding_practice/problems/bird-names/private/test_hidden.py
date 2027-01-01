import random
import unittest

from checklist import load_lines
from correct import correct_log
from spelling import distance


def steps(a, b):
    """Edit distance by plain recursion with a memory."""
    seen = {}

    def go(i, j):
        if i == len(a) or j == len(b):
            return len(a) - i + len(b) - j
        if (i, j) not in seen:
            seen[i, j] = min(go(i + 1, j + 1) + (a[i] != b[j]), go(i + 1, j) + 1, go(i, j + 1) + 1)
        return seen[i, j]

    return go(0, 0)


class HiddenTest(unittest.TestCase):
    def test_first_line_is_kept(self):
        self.assertEqual(load_lines("data/small_checklist.txt")[0], "barn owl")

    def test_random_words(self):
        rng = random.Random(1)
        word = lambda: "".join(rng.choice("abc") for _ in range(rng.randint(1, 7)))
        for _ in range(300):
            a, b = word(), word()
            self.assertEqual(distance(a, b), steps(a, b), (a, b))

    def test_random_logs(self):
        rng = random.Random(2)
        word = lambda: "".join(rng.choice("abcd") for _ in range(rng.randint(1, 8)))
        for _ in range(60):
            names = sorted({word() for _ in range(12)}, key=lambda _: rng.random())
            entries = [word() for _ in range(6)]
            wanted = [min(names, key=lambda n: (steps(e, n), n)) for e in entries]
            self.assertEqual(correct_log(entries, names), wanted, (entries, names))
