"""
Unit tests for top_k_frequent.py — LeetCode 347 (Top K Frequent Elements)
"""
import random
from collections import Counter

import pytest

from dsa.heap.top_k_frequent import Solution, sanitize, top_k_frequent_words_in_sentence


@pytest.mark.parametrize("nums, k, want", [
    # LeetCode examples
    ([1, 1, 1, 2, 2, 3],  2, {1, 2}),
    ([1],                  1, {1}),

    # All same frequency — any k elements are valid; use a set to check containment
    ([1, 2, 3],            2, {1, 2, 3}),   # any 2 of the 3

    # Tie-breaking — only the top-1 most frequent matters
    ([4, 4, 4, 2, 2, 1],  1, {4}),

    # Negative numbers
    ([-1, -1, 2, 2, 2],   1, {2}),

    # k equals total unique elements
    ([5, 5, 4, 4, 3, 3],  3, {3, 4, 5}),
])
def test_topKFrequent(nums, k, want):
    result_set = set(Solution().topKFrequent(nums, k))
    assert len(result_set) == k
    # All returned elements must be in the valid answer set
    assert result_set <= want


@pytest.mark.parametrize("nums, k, want", [
    ([1, 1, 1, 2, 2, 3],  2, {1, 2}),
    ([1],                  1, {1}),
    ([4, 4, 4, 2, 2, 1],  1, {4}),
    ([-1, -1, 2, 2, 2],   1, {2}),
    ([5, 5, 4, 4, 3, 3],  3, {3, 4, 5}),
])
def test_topKFrequentClaude(nums, k, want):
    result_set = set(Solution().topKFrequentClaude(nums, k))
    assert len(result_set) == k
    assert result_set <= want


def test_top_k_frequent_versions_match_counts():
    # ties at the kth count make several answers right, so compare counts
    rng = random.Random(347)
    for _ in range(200):
        nums = [rng.randint(0, 5) for _ in range(rng.randint(1, 20))]
        count = Counter(nums)
        counts = sorted(count.values(), reverse=True)
        k = rng.randint(1, len(counts))
        for method in ["topKFrequent", "topKFrequentClaude", "topKFrequentMaxHeap"]:
            got = sorted((count[num] for num in getattr(Solution(), method)(nums, k)), reverse=True)
            assert got == counts[:k], (method, nums, k)


@pytest.mark.parametrize("word, want", [
    # same cases as Test_sanitize in go/dsa/heap/top_k_frequent_test.go
    ("abc",      "abc"),
    ("a!@#b!@c", "abc"),
    ("!@x#@yz",  "xyz"),
    ("def!@#",   "def"),
    ("!@#$%",    ""),
    ("",         ""),
    ("AbC",      "AbC"),  # not in Go's table: capitals are letters too
])
def test_sanitize(word, want):
    assert sanitize(word) == want


def test_top_k_frequent_words_in_sentence():
    # same cases as Test_topKFrequentWordsInSentence in go/dsa/heap/top_k_frequent_test.go
    sentence = "    a!@#b!@c    d#@!e!#@f!@    !@x#@yz    d!@#ef$#@!   x#@y!@z$   !@d$#e!f g$@h!i"
    assert top_k_frequent_words_in_sentence(sentence, 2) == ["def", "xyz"]
    assert top_k_frequent_words_in_sentence(sentence, 4) == ["def", "xyz", "abc", "ghi"]  # ties alphabetical
    assert top_k_frequent_words_in_sentence("!!! bb a b!b #", 2) == ["bb", "a"]  # no letters, no word

