"""
Unit tests for shortest_substrings.py — LeetCode 3076
"""

import random

import pytest

from dsa.trie.shortest_substrings import Solution


def shortest_substrings_brute(arr: list[str]) -> list[str]:
    """Try each string's substrings from the shortest up, keep those found
    in no other string, and take the smallest of the first length with any."""
    answer = []
    for i, s in enumerate(arr):
        others = arr[:i] + arr[i + 1:]
        best = ""
        for length in range(1, len(s) + 1):
            unique = [s[k:k + length] for k in range(len(s) - length + 1)
                      if not any(s[k:k + length] in o for o in others)]
            if unique:
                best = min(unique)
                break
        answer.append(best)
    return answer


def random_strings(rng: random.Random, n: int, max_len: int, alphabet: str) -> list[str]:
    return ["".join(rng.choice(alphabet) for _ in range(rng.randint(1, max_len)))
            for _ in range(n)]


@pytest.mark.parametrize("arr, want", [
    # same cases as Test_shortestSubstrings in go/dsa/trie/shortest_substrings_test.go
    (["cab", "ad", "bad", "c"], ["ab", "", "ba", ""]),
    (["abc", "bcd", "abcd"], ["", "", "abcd"]),
    (["abc", "d"], ["a", "d"]),
    (["abc", "abc"], ["", ""]),
    (["a", "b", "c"], ["a", "b", "c"]),
    (["a", "a"], ["", ""]),
    (["ab", "abc"], ["", "c"]),
    (["aaa", "bbb"], ["a", "b"]),
    # "c" and "b" are both unique to "cb"; "b" is smaller though it comes later
    (["cb", "a"], ["b", "a"]),
], ids=["leetcode_example_1", "leetcode_example_2", "two_disjoint_strings", "identical_strings",
        "one_char_strings_distinct", "one_char_strings_duplicate", "substring_overlap",
        "repeated_chars_in_string", "lexicographic_tiebreak"])
def test_shortestSubstrings(arr, want):
    assert Solution().shortestSubstrings(arr) == want


def test_shortestSubstrings_matches_brute():
    rng = random.Random(5)
    for _ in range(3000):
        arr = random_strings(rng, rng.randint(2, 6), 6, "ab")
        assert Solution().shortestSubstrings(arr) == shortest_substrings_brute(arr), arr


@pytest.mark.parametrize("alphabet", ["ab", "abcdefghijklmnopqrstuvwxyz"])
def test_shortestSubstrings_large_inputs(alphabet):
    # LeetCode's limits: 100 strings of up to 20 letters, half at full
    # length; a two-letter alphabet makes most short substrings shared
    rng = random.Random(6)
    arr = random_strings(rng, 100, 20, alphabet)
    arr[:50] = [s.ljust(20, alphabet[0]) for s in arr[:50]]
    assert Solution().shortestSubstrings(arr) == shortest_substrings_brute(arr)
