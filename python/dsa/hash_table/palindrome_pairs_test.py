"""
Unit tests for palindrome_pairs.py — LeetCode 336
"""

import random

import pytest

from dsa.hash_table.palindrome_pairs import Solution


@pytest.mark.parametrize("words, want", [
    # same cases as Test_palindromePairs in go/dsa/hash_table/palindrome_pairs_test.go
    (["abcd", "dcba", "lls", "s", "sssll"], [[0, 1], [1, 0], [3, 2], [2, 4]]),
    (["bat", "tab", "cat"],                 [[0, 1], [1, 0]]),
    (["a", ""],                             [[0, 1], [1, 0]]),
    (["aa", "bb"],                          []),
    (["abc"],                               []),
    (["abcxyx", "cba"],                     [[0, 1]]),
])
def test_palindrome_pairs(words, want):
    assert sorted(Solution().palindromePairs(words)) == sorted(want)


def every_pair(words: list[str]) -> list[list[int]]:
    return [[i, j] for i, a in enumerate(words) for j, b in enumerate(words)
            if i != j and a + b == (a + b)[::-1]]


def test_palindrome_pairs_match_every_pair():
    rng = random.Random(336)
    for _ in range(300):
        words: list[str] = []
        while len(words) < rng.randint(1, 8):
            word = "".join(rng.choice("ab") for _ in range(rng.randint(0, 3)))  # "" too
            if word not in words:  # LeetCode's words are unique
                words.append(word)
        assert sorted(Solution().palindromePairs(words)) == sorted(every_pair(words)), words


def test_palindrome_pairs_many_words():
    # 1,500 distinct words over two letters, up to 11 long
    rng = random.Random(5000)
    words: set[str] = set()
    while len(words) < 1500:
        words.add("".join(rng.choice("ab") for _ in range(rng.randint(1, 11))))
    words_list = sorted(words)
    got = Solution().palindromePairs(words_list)
    assert sorted(got) == sorted(every_pair(words_list))
