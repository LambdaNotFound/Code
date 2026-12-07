"""
Unit tests for wildcard_matching.py — LeetCode 44
"""

import fnmatch
import random

import pytest

from dsa.dp.wildcard_matching import Solution


@pytest.mark.parametrize("s, p, want", [
    # same cases as Test_isMatch in go/dsa/dp/wildcard_matching_test.go
    ("aa",    "a",     False),
    ("aa",    "*",     True),
    ("cb",    "?a",    False),
    ("adceb", "*a*b",  True),
    ("acdcb", "a*c?b", False),
    ("",      "*",     True),
    ("",      "",      True),
    ("a",     "",      False),
    ("abc",   "a?c",   True),
    ("abc",   "***",   True),
])
def test_is_match(s, p, want):
    assert Solution().isMatch(s, p) is want


def test_is_match_agrees_with_fnmatch():
    # fnmatchcase gives * and ? the same meaning; the alphabet avoids its [ ] sets
    rng = random.Random(44)
    for _ in range(500):
        s = "".join(rng.choice("ab") for _ in range(rng.randint(0, 8)))
        p = "".join(rng.choice("ab?*") for _ in range(rng.randint(0, 6)))
        assert Solution().isMatch(s, p) == fnmatch.fnmatchcase(s, p), (s, p)


def test_is_match_long_input():
    # 500 × 500 cells, a quarter of LeetCode's largest table, keeps the test fast
    s = "ab" * 250
    assert Solution().isMatch(s, "*b" * 250) is True
    assert Solution().isMatch(s, "*a" * 250) is False
