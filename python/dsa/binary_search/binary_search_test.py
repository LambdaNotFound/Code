"""
Unit tests for binary_search.py — LC 33: Search in Rotated Sorted Array,
LC 81: Search in Rotated Sorted Array II, LC 153 and 154: Find Minimum in
Rotated Sorted Array, LC 34: Find First and Last Position, LC 278: First Bad
Version, LC 704: Binary Search, LC 74 and 240: Search a 2D Matrix
"""

import pytest

from dsa.binary_search import binary_search as bs
from dsa.binary_search.binary_search import Solution


@pytest.mark.parametrize("n, first_bad, want", [
    # LeetCode example
    (5, 4, 4),

    # First version is bad
    (1, 1, 1),

    # Last version is bad
    (10, 10, 10),

    # Second version is bad
    (5, 2, 2),

    # Large n
    (2**31 - 1, 2**31 - 1, 2**31 - 1),

    # Two versions, first is bad
    (2, 1, 1),

    # Two versions, second is bad
    (2, 2, 2),

    # First bad version is the first one checked
    (5, 3, 3),

    # LeetCode's largest n
    (2**31 - 1, 1702766719, 1702766719),
])
def test_firstBadVersion(monkeypatch, n, first_bad, want):
    def is_bad_version(version):
        assert 1 <= version <= n  # no other version exists
        return version >= first_bad

    monkeypatch.setattr(bs, "isBadVersion", is_bad_version)
    assert Solution().firstBadVersion(n) == want


# ── 33. Search in Rotated Sorted Array ───────────────────────────────────────

@pytest.mark.parametrize("nums, target, want", [
    # LC example: rotated, target on the left segment
    ([4, 5, 6, 7, 0, 1, 2],    0,      4),

    # target not present
    ([4, 5, 6, 7, 0, 1, 2],    3,      -1),

    # single-element match
    ([1],                       1,      0),

    # single element, no match
    ([1],                       2,      -1),

    # no rotation (sorted): target at the beginning
    ([1, 2, 3, 4, 5],          1,      0),

    # no rotation: target at the end
    ([1, 2, 3, 4, 5],          5,      4),

    # rotation point at index 1
    ([2, 0, 1],                 0,      1),

    # target is the rotation pivot
    ([6, 7, 0, 1, 2, 3, 4, 5], 6,      0),

    # empty array
    ([],                        3,      -1),

    # the rest of Test_bsearchRotatedSortedArray in
    # go/dsa/binary_search/binary_search_test.go
    ([1],                       0,      -1),
    ([4, 5, 6, 7, 0, 1, 2],    6,      2),
    ([3, 1],                    1,      1),
    ([1, 2, 3, 4, 5],          3,      2),
    ([4, 5, 6, 7, 0, 1, 2],    4,      0),
    ([4, 5, 6, 7, 0, 1, 2],    2,      6),
    ([2, 0],                    2,      0),  # two values, target first
    ([6, 0, 2, 4],              6,      0),
])
def test_search(nums, target, want):
    assert Solution().search(nums, target) == want


# ── 81. Search in Rotated Sorted Array II ────────────────────────────────────

@pytest.mark.parametrize("nums, target, want", [
    # LC example: contains duplicates, target present
    ([2, 5, 6, 0, 0, 1, 2],    0,      True),

    # LC example: target absent
    ([2, 5, 6, 0, 0, 1, 2],    3,      False),

    # all duplicates, target matches
    ([1, 1, 1, 1, 1],           1,      True),

    # all duplicates, target absent
    ([1, 1, 1, 1, 1],           2,      False),

    # duplicates at both ends obscure rotation point
    ([3, 1, 2, 3, 3, 3, 3],    2,      True),

    # single element match
    ([1],                       1,      True),

    # single element no match
    ([1],                       0,      False),

    # no rotation, with duplicates
    ([1, 1, 2, 3, 4, 4],        4,      True),
    ([1, 1, 2, 3, 4, 4],        5,      False),

    # left half sorted (nums[mid] > nums[right]); target inside left half → right = mid-1
    ([3, 4, 5, 1, 1, 2],        4,      True),

    # left half sorted; target outside left half → left = mid+1
    ([3, 4, 5, 1, 1, 2],        1,      True),

    # the rest of Test_searchRotatedSortedArrayII in
    # go/dsa/binary_search/rotated_and_matrix_test.go
    ([1, 0, 1, 1, 1],           0,      True),
    ([2, 2, 2, 2],              2,      True),
    ([2, 2, 2, 2],              3,      False),
    ([1, 2, 3, 4, 5],           4,      True),
    ([3, 1, 1],                 3,      True),
    ([3, 4, 5, 1, 2],           4,      True),
    ([3, 4, 5, 1, 2],           1,      True),
    ([3, 4, 5, 1, 2],           6,      False),
    ([1, 2, 0],                 1,      True),  # target is first
    ([0, 0, 1, 0],              1,      True),  # shrinks right by only one
])
def test_searchWithDuplicates(nums, target, want):
    assert Solution().searchWithDuplicates(nums, target) == want


# ── 153, 154. Find Minimum in Rotated Sorted Array ───────────────────────────

@pytest.mark.parametrize("method", ["findMin", "findMinWithDuplicates"])
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_findMinInRotatedSortedArray in
    # go/dsa/binary_search/rotated_and_matrix_test.go
    ([3, 4, 5, 1, 2],       1),
    ([4, 5, 6, 7, 0, 1, 2], 0),
    ([11, 13, 15, 17],      11),
    ([1],                   1),
    ([2, 1],                1),
    ([1, 2],                1),
    ([2, 3, 4, 5, 1],       1),
])
def test_findMin(method, nums, want):
    assert getattr(Solution(), method)(nums) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_findMinInRotatedSortedArrayII
    ([2, 2, 2, 0, 1], 0),
    ([1, 1, 1, 1],    1),
    ([1, 3, 3],       1),
    ([3, 1, 3, 3, 3], 1),
    ([1, 1, 0, 1],    0),  # shrinks right by only one
])
def test_findMinWithDuplicates(nums, want):
    assert Solution().findMinWithDuplicates(nums) == want


# ── 34. Find First and Last Position of Element in Sorted Array ──────────────

@pytest.mark.parametrize("method", ["searchRange", "searchRangeBisect"])
@pytest.mark.parametrize("nums, target, want", [
    # same cases as Test_searchRange and Test_searchRangeSearch in
    # go/dsa/binary_search/binary_search_test.go
    ([5, 7, 7, 8, 8, 10], 8, [3, 4]),
    ([5, 7, 7, 8, 8, 10], 6, [-1, -1]),
    ([],                  8, [-1, -1]),
    ([1, 2, 3, 4, 5],     3, [2, 2]),
    ([2, 2, 2, 2],        2, [0, 3]),
    ([1, 1, 2, 3],        1, [0, 1]),
    ([1, 2, 3, 3],        3, [2, 3]),
    ([5],                 5, [0, 0]),
    ([5],                 6, [-1, -1]),

    # smaller than every element
    ([5],                 4, [-1, -1]),
])
def test_searchRange(method, nums, target, want):
    assert getattr(Solution(), method)(nums, target) == want


# ── 704. Binary Search ───────────────────────────────────────────────────────

@pytest.mark.parametrize("nums, target, want", [
    # same cases as Test_binarySearch in go/dsa/binary_search/binary_search_test.go
    ([-1, 0, 3, 5, 9, 12], 9,  4),
    ([-1, 0, 3, 5, 9, 12], 2,  -1),
    ([1, 2, 3, 4, 5],      1,  0),
    ([1, 2, 3, 4, 5],      5,  4),
    ([7],                  7,  0),
    ([7],                  3,  -1),
    ([-5, -3, -1, 0, 2],   -3, 1),
])
def test_binarySearch(nums, target, want):
    assert Solution().binarySearch(nums, target) == want


# ── 74. Search a 2D Matrix ───────────────────────────────────────────────────

@pytest.mark.parametrize("matrix, target, want", [
    # same cases as Test_searchMatrix in go/dsa/binary_search/rotated_and_matrix_test.go
    ([[1, 3, 5, 7], [10, 11, 16, 20], [23, 30, 34, 60]], 3,  True),
    ([[1, 3, 5, 7], [10, 11, 16, 20], [23, 30, 34, 60]], 13, False),
    ([[1]],                  1,  True),
    ([[1]],                  2,  False),
    ([[1, 3, 5], [7, 9, 11]], 11, True),
    ([[1, 3, 5], [7, 9, 11]], 1,  True),
    ([[5, 10], [15, 20]],    3,  False),
    ([[5, 10], [15, 20]],    25, False),
])
def test_searchMatrix(matrix, target, want):
    assert Solution().searchMatrix(matrix, target) is want


# ── 240. Search a 2D Matrix II ───────────────────────────────────────────────

MATRIX = [
    [1, 4, 7, 11, 15],
    [2, 5, 8, 12, 19],
    [3, 6, 9, 16, 22],
    [10, 13, 14, 17, 24],
    [18, 21, 23, 26, 30],
]


@pytest.mark.parametrize("matrix, target, want", [
    # same cases as Test_searchMatrix2 in go/dsa/binary_search/rotated_and_matrix_test.go
    (MATRIX,                            5,  True),
    (MATRIX,                            20, False),
    ([[5]],                             5,  True),
    ([[5]],                             3,  False),
    ([[1, 2, 3], [4, 5, 6], [7, 8, 9]], 3,  True),
    ([[1, 2, 3], [4, 5, 6], [7, 8, 9]], 7,  True),
    ([],                                1,  False),

    ([[]],                              1,  False),
])
def test_searchMatrix2(matrix, target, want):
    assert Solution().searchMatrix2(matrix, target) is want
