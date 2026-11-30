"""
Unit tests for median_of_two_sorted_arrays.py — LeetCode 4: Median of Two
Sorted Arrays
"""

import pytest

from dsa.binary_search.median_of_two_sorted_arrays import Solution

METHODS = ["findMedianSortedArrays", "findMedianSortedArraysMerging"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("nums1, nums2, want", [
    # same cases as Test_findMedianSortedArrays in
    # go/dsa/binary_search/median_of_two_sorted_arrays_test.go
    ([1, 3],          [2],          2.0),
    ([1, 2],          [3, 4],       2.5),
    ([],              [2, 3],       2.5),
    ([1, 2, 3],       [],           2.0),
    ([1, 2, 3, 4, 5], [100],        3.5),
    ([-5, -3, -1],    [-2, 4, 6],   -1.5),
    ([1, 1],          [1, 1],       1.0),
    ([1, 2],          [3, 4, 5],    3.0),
    ([10, 20, 30],    [5, 6, 7],    8.5),
    ([1, 5, 6, 7],    [2, 3, 4, 8], 4.5),  # the search changes direction
    ([1],             [2],          1.5),
    ([3],             [1, 2, 4, 5], 3.0),
    ([],              [],           0.0),
])
def test_findMedianSortedArrays(method, nums1, nums2, want):
    got = getattr(Solution(), method)(nums1, nums2)
    assert got == want
    assert isinstance(got, float)
