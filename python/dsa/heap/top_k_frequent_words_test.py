"""
Unit tests for top_k_frequent_words.py — LeetCode 692
"""

import random
from collections import Counter

import pytest

from dsa.heap.top_k_frequent_words import Solution


@pytest.mark.parametrize("words, k, want", [
    # same cases as Test_topKFrequentWords in go/dsa/heap/top_k_frequent_words_test.go
    (["i", "love", "leetcode", "i", "love", "coding"],                            2, ["i", "love"]),
    (["the", "day", "is", "sunny", "the", "the", "the", "sunny", "is", "is"],     4, ["the", "is", "sunny", "day"]),
    (["a"],                                                                       1, ["a"]),
    (["apple", "banana", "apple", "apple"],                                       1, ["apple"]),
    (["a", "b", "c", "a", "b", "c"],                                              2, ["a", "b"]),
    (["z", "m", "a"],                                                             3, ["a", "m", "z"]),
])
def test_top_k_frequent_words(words, k, want):
    assert Solution().topKFrequent(words, k) == want


def test_top_k_frequent_words_matches_sorting():
    rng = random.Random(692)
    for _ in range(200):
        words = [rng.choice(["a", "b", "ab", "ba", "c"]) for _ in range(rng.randint(1, 15))]
        count = Counter(words)
        ranked = sorted(count, key=lambda w: (-count[w], w))
        k = rng.randint(1, len(ranked))
        assert Solution().topKFrequent(words, k) == ranked[:k], (words, k)
