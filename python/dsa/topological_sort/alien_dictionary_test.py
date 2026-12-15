"""
Unit tests for alien_dictionary.py — LeetCode 269
"""

import random
import string
from itertools import permutations

import pytest

from dsa.topological_sort.alien_dictionary import Solution

METHODS = ["alienOrder", "alienOrderDFS"]


def sorted_under(order: str, words: list[str]) -> bool:
    """Is words sorted when letters rank by their place in order? Whole
    words compare: the first differing letter decides, and a word sorts
    after its own prefix."""
    rank = {ch: i for i, ch in enumerate(order)}
    keys = [[rank[ch] for ch in w] for w in words]
    return all(k1 <= k2 for k1, k2 in zip(keys, keys[1:]))


def assert_valid_alien_order(words: list[str], result: str) -> None:
    """result holds each letter of words exactly once and nothing else,
    and words is sorted under it."""
    assert sorted(result) == sorted({ch for w in words for ch in w}), result
    assert sorted_under(result, words), (words, result)


def alien_order_brute(words: list[str]) -> bool:
    """Does any ordering of the words' letters sort the words?"""
    letters = sorted({ch for w in words for ch in w})
    return any(sorted_under("".join(p), words) for p in permutations(letters))


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("words, expect_empty", [
    # same cases as Test_alienOrder in go/dsa/topological_sort/alien_dictionary_test.go
    (["z", "x"], False),
    (["z", "x", "z"], True),
    (["abc", "ab"], True),
    (["aaa", "aa", "a"], True),
    (["ab", "abc"], False),
    (["abc"], False),
    (["aa", "aa"], False),
    (["a", "b", "c"], False),
    # letters that appear only after the first difference still count
    (["ac", "bd"], False),
    # the same rule twice, from two pairs
    (["ab", "b", "ca", "cb"], False),
    (["ab", "bc", "ca", "ab"], True),
], ids=["leetcode_example2", "leetcode_example3_cycle", "prefix_invalid",
        "prefix_chain_invalid", "prefix_valid", "single_word", "all_same",
        "no_ordering_needed", "unordered_tail_letters", "repeated_rule", "longer_cycle"])
def test_alienOrder(method, words, expect_empty):
    got = getattr(Solution(), method)(words)
    if expect_empty:
        assert got == ""
    else:
        assert_valid_alien_order(words, got)


@pytest.mark.parametrize("method", METHODS)
def test_alienOrder_leetcode_example1(method):
    # the rules fix the whole order: w<e, e<r, r<t, t<f
    assert getattr(Solution(), method)(["wrt", "wrf", "er", "ett", "rftt"]) == "wertf"


def test_alienOrder_matches_brute():
    rng = random.Random(7)
    sol = Solution()
    outcomes = {True: 0, False: 0}
    for _ in range(3000):
        alphabet = string.ascii_lowercase[:rng.randint(1, 5)]
        words = ["".join(rng.choice(alphabet) for _ in range(rng.randint(1, 4)))
                 for _ in range(rng.randint(1, 6))]
        possible = alien_order_brute(words)
        outcomes[possible] += 1
        for method in METHODS:
            got = getattr(sol, method)(words)
            if possible:
                assert_valid_alien_order(words, got)
            else:
                assert got == "", (method, words)
    # both outcomes must be exercised
    assert min(outcomes.values()) > 500


@pytest.mark.parametrize("method", METHODS)
def test_alienOrder_large_inputs(method):
    rng = random.Random(8)
    letters = list(string.ascii_lowercase)
    rng.shuffle(letters)
    order = "".join(letters)
    rank = {ch: i for i, ch in enumerate(order)}
    solve = getattr(Solution(), method)

    # 26 one-letter words in the alien order force that exact order
    assert solve(list(order)) == order

    # LeetCode's limits: 100 words of 100 letters, sorted under the order
    words = sorted(("".join(rng.choice(order) for _ in range(100)) for _ in range(100)),
                   key=lambda w: [rank[ch] for ch in w])
    assert_valid_alien_order(words, solve(words))

    # Repeating the first word after the 99th closes a cycle: adjacent pairs
    # chain words[0][0] up to words[98][0], then the last pair puts
    # words[98][0] before words[0][0].
    assert words[0][0] != words[98][0]
    assert solve(words[:99] + [words[0]]) == ""
