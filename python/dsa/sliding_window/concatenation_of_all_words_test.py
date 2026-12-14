"""
Unit tests for concatenation_of_all_words.py — LeetCode 30
"""

import random
from collections import Counter

import pytest

from dsa.sliding_window.concatenation_of_all_words import Solution


@pytest.mark.parametrize("s, words, want", [
    ("barfoothefoobarman", ["foo", "bar"], [0, 9]),
    ("wordgoodgoodgoodbestword", ["word", "good", "best", "word"], []),
    ("barfoofoobarthefoobarman", ["bar", "foo", "the"], [6, 9, 12]),
    ("aaa", ["a"], [0, 1, 2]),
    ("aaaa", ["aa", "aa"], [0]),
    ("lingmindraboofooowingdrabo", ["fooo", "barr", "wing", "ding", "wing"], []),
])
def test_find_substring(s, words, want):
    assert sorted(Solution().findSubstring(s, words)) == want


def find_substring_brute(s, words):
    """Check every start by counting its words."""
    word_len, total = len(words[0]), len(words[0]) * len(words)
    want = Counter(words)
    return [i for i in range(len(s) - total + 1)
            if Counter(s[i + j * word_len : i + (j + 1) * word_len] for j in range(len(words))) == want]


def test_find_substring_matches_brute():
    rng = random.Random(30)
    for _ in range(500):
        word_len = rng.randint(1, 2)
        words = ["".join(rng.choice("ab") for _ in range(word_len)) for _ in range(rng.randint(1, 3))]
        s = "".join(rng.choice("ab") for _ in range(rng.randrange(16)))
        assert sorted(Solution().findSubstring(s, words)) == find_substring_brute(s, words), (s, words)


def test_find_substring_large_inputs():
    # LeetCode's limits: s up to 10^4, up to 5000 words of up to 30 letters.
    # 5000 words "a" in a run of 10^4 a's: every start up to 5000 matches.
    assert sorted(Solution().findSubstring("a" * 10_000, ["a"] * 5000)) == list(range(5001))
    rng = random.Random(31)
    s = "".join(rng.choice("ab") for _ in range(10_000))
    words = ["".join(rng.choice("ab") for _ in range(2)) for _ in range(6)]
    assert sorted(Solution().findSubstring(s, words)) == find_substring_brute(s, words)
