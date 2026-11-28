"""
Unit tests for ranges.py — the ranges template, LeetCode 228: Summary Ranges and 163: Missing Ranges
"""

import pytest

from dsa.array.ranges import Solution

SUMMARY_METHODS = ["summaryRanges", "summaryRangesClaude"]


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_linearScan in go/dsa/array/ranges_test.go
    ([1, 2, 3, 4],     []),
    ([1, 3],           [[2, 2]]),
    ([1, 4, 7, 10],    [[2, 3], [5, 6], [8, 9]]),
    ([0, 1, 3, 4, 7],  [[2, 2], [5, 6]]),
    ([5],              []),
    ([],               []),
])
def test_linearScan(nums, want):
    assert Solution().linearScan(nums) == want


@pytest.mark.parametrize("method", SUMMARY_METHODS)
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_summaryRanges in go/dsa/array/ranges_test.go
    ([0, 1, 2, 4, 5, 7],    ["0->2", "4->5", "7"]),
    ([0, 2, 3, 4, 6, 8, 9], ["0", "2->4", "6", "8->9"]),
    ([],                    []),
    ([42],                  ["42"]),
    ([1, 2, 3, 4, 5],       ["1->5"]),
    ([1, 3, 5, 7],          ["1", "3", "5", "7"]),
    # negatives, across zero
    ([-3, -2, -1, 0, 2],    ["-3->0", "2"]),
])
def test_summaryRanges(method, nums, want):
    assert getattr(Solution(), method)(nums) == want


@pytest.mark.parametrize("nums, lower, upper, want", [
    # same cases as Test_findMissingRanges in go/dsa/array/ranges_test.go
    ([0, 1, 3, 50, 75], 0, 99, [[2, 2], [4, 49], [51, 74], [76, 99]]),
    ([],                1, 5,  [[1, 5]]),
    ([1, 2, 3],         1, 3,  []),
    ([3, 4, 5],         1, 5,  [[1, 2]]),
    ([1, 2, 3],         1, 5,  [[4, 5]]),
    ([1, 3],            1, 3,  [[2, 2]]),
    # LeetCode example 2: the whole range is covered
    ([-1],              -1, -1, []),
])
def test_findMissingRanges(nums, lower, upper, want):
    assert Solution().findMissingRanges(nums, lower, upper) == want
