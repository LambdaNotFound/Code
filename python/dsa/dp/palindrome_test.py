"""
Unit tests for palindrome.py — LeetCode 5: Longest Palindromic Substring,
and 647: Palindromic Substrings
"""

import random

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


@pytest.mark.parametrize("s, want", [
    # same cases as Test_countSubstrings in go/dsa/dp/palindrome_test.go
    ("a",   1),
    ("aa",  3),
    ("ab",  2),
    ("abc", 3),
    ("aaa", 6),
    ("aba", 4),
])
def test_countSubstrings(s, want):
    assert Solution().countSubstrings(s) == want


def test_palindromes_match_brute_force():
    rng = random.Random(5)
    for _ in range(300):
        s = "".join(rng.choice("abc") for _ in range(rng.randint(1, 16)))
        spans = [s[i:j] for i in range(len(s)) for j in range(i + 1, len(s) + 1)]
        palindromes = [span for span in spans if span == span[::-1]]
        assert Solution().countSubstrings(s) == len(palindromes), s
        for method in METHODS:
            got = getattr(Solution(), method)(s)
            assert got in palindromes and len(got) == max(map(len, palindromes)), (method, s)

