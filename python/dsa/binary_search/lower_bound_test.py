"""
Unit tests for lower_bound.py — elements appearing more than n/3 times in a
sorted array, a variant of LeetCode 229: Majority Element II
"""

import pytest

from dsa.binary_search.lower_bound import Solution


@pytest.mark.parametrize("arr, want", [
    # same cases as Test_majorityElements in go/dsa/binary_search/lower_bound_test.go
    ([5],                   [5]),
    ([1, 2],                [1, 2]),
    ([2, 2, 2, 2],          [2]),     # reported once
    ([1, 2, 3],             []),      # exactly a third is not enough
    ([1, 1, 2, 2, 2, 3],    [2]),     # 1 is exactly a third
    ([1, 1, 1, 2, 3, 3, 3], [1, 3]),
    ([1, 2, 2, 3, 4],       [2]),     # found only at index n/3
    ([1, 2, 3, 3, 4],       [3]),     # found only at index 2n/3
    ([1, 2, 3, 4, 4, 4],    [4]),
    ([1, 2, 3, 4, 5, 6],    []),
    ([-3, -3, -1, 0],       [-3]),
])
def test_majorityElements(arr, want):
    assert Solution().majorityElements(arr) == want
