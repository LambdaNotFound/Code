"""
Unit tests for hashmap.py — Two Sum (1), Ransom Note (383), Valid Anagram (242),
and the digit-count encoding
"""

import pytest

from dsa.hash_table.hashmap import Solution, encode

# ── 1. Two Sum ────────────────────────────────────────────────────────────────


@pytest.mark.parametrize("nums, target, want", [
    # answer is the first two elements
    ([2, 7, 11, 15],                9,          [0, 1]),
    # answer sits in the middle of the array
    ([3, 2, 4],                     6,          [1, 2]),
    # same value used twice — indices must differ
    ([3, 3],                        6,          [0, 1]),
    # negative numbers
    ([-1, -2, -3, -4, -5],          -8,         [2, 4]),
    # complement appears late; 7 + 2 = 9
    ([1, 5, 3, 7, 2],               9,          [3, 4]),
    # minimal two-element array
    ([0, 4],                        4,          [0, 1]),
    # zero target; -3 + 3 = 0
    ([-3, 0, 3],                    0,          [0, 2]),
    # duplicate zeros far apart; 0 + 0 = 0
    ([0, 4, 3, 0],                  0,          [0, 3]),
    # large values; 1_000_000 + 1 = 1_000_001
    ([1_000_000, 999_999, 1],       1_000_001,  [0, 2]),
    # no valid pair → None
    # no answer: an empty list, where Go returns nil
    ([1, 2, 3],                     10,         []),
])
def test_two_sum(nums, target, want):
    assert Solution().twoSum(nums, target) == want


# ── 383. Ransom Note ──────────────────────────────────────────────────────────

@pytest.mark.parametrize("ransom_note, magazine, want", [
    # letter missing from magazine entirely
    ("a",       "b",    False),
    # magazine has exactly the letters needed
    ("abc",     "abc",  True),
    # magazine has extra letters — still constructible
    ("ab",      "abcd", True),
    # only one 'a' in magazine, need two
    ("aa",      "ab",   False),
    # two 'a's present — sufficient
    ("aa",      "aab",  True),
    # empty ransom note is always constructible
    ("",        "abc",  True),
    # both empty — trivially constructible
    ("",        "",     True),
    # non-empty ransom note, empty magazine
    ("a",       "",     False),
    # all same characters, exact count
    ("aaa",     "aaa",  True),
    # letter not present in magazine at all
    ("z",       "abc",  False),
    # ransom note longer than magazine
    ("abcde",   "abc",  False),
    # single-character match inside a longer magazine
    ("x",       "xyz",  True),
    # case-sensitive: 'A' ≠ 'a'
    ("A",       "a",    False),
    # each magazine letter usable at most once
    ("aabb",    "aabb", True),
    ("aabb",    "ab",   False),
])
def test_can_construct(ransom_note, magazine, want):
    assert Solution().canConstruct(ransom_note, magazine) == want


# ── 242. Valid Anagram ────────────────────────────────────────────────────────

@pytest.mark.parametrize("s, t, want", [
    # LC example: anagram
    ("anagram",     "nagaram",  True),

    # LC example: not an anagram
    ("rat",         "car",      False),

    # identical strings
    ("abc",         "abc",      True),

    # different lengths: s longer than t
    ("ab",          "a",        False),

    # different lengths: t longer than s
    ("a",           "ab",       False),

    # both empty
    ("",            "",         True),

    # single char match
    ("z",           "z",        True),

    # single char mismatch
    ("a",           "b",        False),

    # case-sensitive: uppercase ≠ lowercase
    ("Listen",      "Silent",   False),

    # repeated characters: counts must match exactly
    ("aab",         "bba",      False),
    ("aab",         "aba",      True),
])
def test_isAnagram(s, t, want):
    assert Solution().isAnagram(s, t) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_encode in go/dsa/hash_table/hashmap_test.go
    ("13612344", "2123161112132414"),
    ("aaa",      "3a2a1a"),
    ("abc",      "1a1b1c"),
    ("z",        "1z"),
    ("aabb",     "2a1a2b1b"),
    ("aba",      "2a1b1a"),
])
def test_encode(s, want):
    assert encode(s) == want
