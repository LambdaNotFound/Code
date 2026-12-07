"""
Unit tests for quick_select.py — QuickSelect, not a LeetCode problem
"""

import random

import pytest

from dsa.divide_and_conquer.quick_select import quick_select


@pytest.mark.parametrize("nums, k, want", [
    # same cases as Test_QuickSelect in go/dsa/divide_and_conquer/quick_select_test.go;
    # k is the 0-indexed target in sorted order
    ([3, 2, 1, 5, 6, 4],    0, 1),   # the smallest
    ([3, 2, 1, 5, 6, 4],    5, 6),   # the largest
    ([3, 2, 1, 5, 6, 4],    2, 3),   # middle rank
    ([1, 2, 3, 4, 5],       1, 2),   # already sorted: the pivot is always the largest
    ([5, 4, 3, 2, 1],       3, 4),   # reverse sorted: the pivot is always the smallest
    ([7, 7, 7],             1, 7),
    ([3, 1, 2, 3, 4, 3],    3, 3),
    ([-5, 3, -1, 0, -2, 8], 1, -2),
    ([42],                  0, 42),
])
def test_quick_select(nums, k, want):
    assert quick_select(nums[:], k) == want


def test_quick_select_matches_sorting():
    rng = random.Random(4)
    for _ in range(200):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 30))]
        ascending = sorted(nums)
        for k in range(len(nums)):
            assert quick_select(nums[:], k) == ascending[k], (nums, k)


def test_quick_select_sorted_input_passes_the_recursion_limit():
    # sorted input with k = 0 narrows the range one element at a time: 1,500
    # rounds, which recursion would nest past Python's limit of 1,000
    nums = list(range(1_500))
    assert quick_select(nums, 0) == 0
