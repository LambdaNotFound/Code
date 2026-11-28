"""
Unit tests for string.py — LeetCode 49: Group Anagrams
"""

import pytest

from dsa.string.string import Solution


def normalize(groups: list[list[str]]) -> list[list[str]]:
    """Groups and the strings in them come in any order; sort both."""
    return sorted(sorted(g) for g in groups)


@pytest.mark.parametrize("strs, want", [
    # same cases as Test_groupAnagrams in go/dsa/string/string_test.go
    (["eat", "tea", "tan", "ate", "nat", "bat"], [["bat"], ["nat", "tan"], ["ate", "eat", "tea"]]),
    ([""],               [[""]]),
    (["a"],              [["a"]]),
    (["ab", "ba", "ab"], [["ab", "ab", "ba"]]),

    (["", ""],           [["", ""]]),
    (["abc", "bca", "cab", "d"], [["abc", "bca", "cab"], ["d"]]),
    # same letters, different counts
    (["aab", "abb"],     [["aab"], ["abb"]]),
    # same character sum, different letters
    (["bdddddddddd", "bbbbbbbbbbc"], [["bdddddddddd"], ["bbbbbbbbbbc"]]),
])
def test_groupAnagrams(strs, want):
    assert normalize(Solution().groupAnagrams(strs)) == normalize(want)
