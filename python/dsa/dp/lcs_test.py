"""
Unit tests for lcs.py — LeetCode 1143, 718 and 1048
"""

import pytest

from dsa.dp.lcs import Solution


@pytest.mark.parametrize("text1, text2, want", [
    # same cases as Test_longestCommonSubsequence in go/dsa/dp/lcs_test.go
    ("abcde",  "ace",     3),
    ("abc",    "abc",     3),
    ("abc",    "def",     0),
    ("a",      "a",       1),
    ("a",      "b",       0),
    ("abcba",  "abcbcba", 5),
    ("z",      "z",       1),
    ("AGGTAB", "GXTXAYB", 4),

    ("ace",    "abcde",   3),  # the order of the arguments does not matter
    ("bl",     "yby",     1),
    ("abc",    "cba",     1),  # a subsequence keeps the order
])
def test_longestCommonSubsequence(text1, text2, want):
    assert Solution().longestCommonSubsequence(text1, text2) == want


@pytest.mark.parametrize("nums1, nums2, want", [
    # same cases as Test_findLength in go/dsa/dp/lcs_test.go
    ([1, 2, 3, 2, 1], [3, 2, 1, 4, 7], 3),
    ([0, 0, 0, 0, 0], [0, 0, 0, 0, 0], 5),
    ([1, 2, 3],       [4, 5, 6],       0),
    ([1, 2, 3],       [3, 4, 5],       1),
    ([1, 2, 3, 4],    [1, 2, 3, 4],    4),
    ([1, 2, 3],       [4, 2, 3],       2),
    ([1, 2, 3],       [1, 2, 5],       2),

    ([1, 2, 3, 4],    [1, 9, 3, 4],    2),  # contiguous: 1 and 3 4 don't join
])
def test_findLength(nums1, nums2, want):
    assert Solution().findLength(nums1, nums2) == want


@pytest.mark.parametrize("words, want", [
    # same cases as Test_longestStrChain in go/dsa/dp/lcs_test.go
    (["a", "b", "ba", "bca", "bda", "bdca"],          4),
    (["xbc", "pcxbcf", "xb", "cxbc", "pcxbc"],        5),
    (["abcd", "dbqca"],                               1),
    (["a"],                                           1),
    (["ab", "cd", "ef"],                              1),
    (["a", "b", "c"],                                 1),
    (["a", "abc", "abcde"],                           1),  # a gap of two characters
    (["abc", "def", "ghij"],                          1),
    (["a", "ba", "cba", "dcba"],                      4),  # remove the leading character
    (["ab", "aXb", "aXYb"],                           3),  # remove a middle character
    (["bdca", "bda", "ba", "a"],                      4),  # input in reverse length order
    (["a", "ab", "abc", "abcd"],                      4),
    (["a", "ab", "abc", "b", "bc", "bcd", "bcde"],    4),
    (["a", "ab", "ac", "abc", "abcd"],                4),
])
def test_longestStrChain(words, want):
    assert Solution().longestStrChain(words) == want
