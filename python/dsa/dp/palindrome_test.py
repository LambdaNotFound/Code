"""
Unit tests for palindrome.py — LeetCode 5: Longest Palindromic Substring
"""

import pytest

from dsa.dp.palindrome import Solution


METHODS = ["longestPalindrome", "longestPalindromeOptimized"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("s, want", [
    # same cases as Test_longestPalindrome in go/dsa/dp/palindrome_test.go
    ("babad",     "bab"),  # "aba" is also right; see the length check below
    ("cbbd",      "bb"),
    ("a",         "a"),
    ("aaaa",      "aaaa"),
    ("racecar",   "racecar"),
    ("abcd",      "a"),
    ("aabb",      "aa"),
    ("xabacabay", "abacaba"),

    ("ac",        "a"),
    ("bb",        "bb"),
    ("abb",       "bb"),          # even palindrome at the end
    ("forgeeksskeegfor", "geeksskeeg"),
    # reversed s shares "abacd" with s, which is no palindrome
    ("abacdfgdcaba", "aba"),
])
def test_longestPalindrome(method, s, want):
    got = getattr(Solution(), method)(s)
    # any longest palindrome is accepted, so check its properties
    assert got in s
    assert got == got[::-1]
    assert len(got) == len(want)
