"""
Unit tests for find_kth_largest.py — LeetCode 215
"""

import random

import pytest

from dsa.divide_and_conquer.find_kth_largest import Solution

METHODS = ["findKthLargest", "findKthLargestAlt"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("nums, k, want", [
    # same cases as Test_findKthLargest in go/dsa/divide_and_conquer/find_kth_largest_test.go
    ([3, 2, 1, 5, 6, 4],           2, 5),   # LeetCode example 1
    ([3, 2, 3, 1, 2, 4, 5, 5, 6],  4, 4),   # LeetCode example 2
    ([3, 2, 1, 5, 6, 4],           1, 6),   # k = 1: the largest
    ([5, 3, 1, 2, 4],              5, 1),   # k = n: the smallest
    ([1, 2, 3, 4, 5],              2, 4),   # already sorted
    ([5, 4, 3, 2, 1],              3, 3),   # reverse sorted
    ([7, 7, 7],                    2, 7),   # all the same
    ([3, 1, 2, 3, 4, 3],           3, 3),   # scattered duplicates
    ([-10000, 10000, -1, 0],       3, -1),  # LeetCode's value bounds
    ([42],                         1, 42),
])
def test_find_kth_largest(method, nums, k, want):
    assert getattr(Solution(), method)(nums[:], k) == want


@pytest.mark.parametrize("method", METHODS)
def test_find_kth_largest_largest_inputs(method):
    # LeetCode's largest input: 10⁵ values in [-10⁴, 10⁴], sorted with five
    # copies of each, and all equal; the inputs that took seconds in Go with a
    # last-element pivot and a two-way split
    n = 100_000
    ascending = [i // 5 - 10_000 for i in range(n)]
    find = getattr(Solution(), method)
    assert find(ascending[:], n) == -10_000
    assert find(ascending[:], 1) == 9_999
    assert find(ascending[:], n // 2) == 0
    assert find([7] * n, n // 2) == 7


@pytest.mark.parametrize("method", METHODS)
def test_find_kth_largest_matches_sorting(method):
    rng = random.Random(215)
    find = getattr(Solution(), method)
    for _ in range(200):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 30))]  # values repeat
        ascending = sorted(nums)
        for k in range(1, len(nums) + 1):
            assert find(nums[:], k) == ascending[-k], (nums, k)


def test_partition_three_blocks():
    # below lt every value is less than the pivot, [lt, gt] holds only the
    # pivot, above gt every value is greater, the range keeps its values, and
    # nothing outside it moves
    rng = random.Random(48)
    for _ in range(500):
        before = [rng.randint(0, 6) for _ in range(rng.randint(1, 20))]
        left = rng.randrange(len(before))
        right = rng.randint(left, len(before) - 1)

        arr = before[:]
        lt, gt = Solution._partition(arr, left, right)

        assert left <= lt <= gt <= right
        pivot = arr[lt]
        assert all(v < pivot for v in arr[left:lt]), arr
        assert all(v == pivot for v in arr[lt:gt + 1]), arr
        assert all(v > pivot for v in arr[gt + 1:right + 1]), arr
        assert arr[:left] == before[:left] and arr[right + 1:] == before[right + 1:]
        assert sorted(arr[left:right + 1]) == sorted(before[left:right + 1])
