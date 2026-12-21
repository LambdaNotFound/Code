"""
Unit tests for find_k_closest_elements.py — LeetCode 658: Find K Closest Elements
"""

import random

import pytest

from dsa.binary_search.find_k_closest_elements import Solution


@pytest.mark.parametrize("arr, k, x, want", [
    # LeetCode examples
    ([1, 2, 3, 4, 5], 4, 3, [1, 2, 3, 4]),       # a tie takes the smaller
    ([1, 1, 2, 3, 4, 5], 4, -1, [1, 1, 2, 3]),   # x left of the array

    ([1, 2, 3, 4, 5], 2, 9, [4, 5]),             # x right of the array
    ([1, 2, 3], 3, 100, [1, 2, 3]),              # k is the whole array
    ([5], 1, 0, [5]),
    ([0, 1, 50, 51], 2, 26, [1, 50]),            # x falls in a gap, where 1 ties with 51
    ([1, 1, 2, 2, 2, 2, 2, 3, 3], 3, 3, [2, 3, 3]),  # needs signed distances
])
def test_findClosestElements(arr, k, x, want):
    assert Solution().findClosestElements(arr, k, x) == want


def test_findClosestElements_matches_sorting():
    rng = random.Random(658)
    for _ in range(5000):
        # A small range of values, so many elements repeat.
        arr = sorted(rng.randint(-4, 7) for _ in range(rng.randint(1, 10)))
        k, x = rng.randint(1, len(arr)), rng.randint(-7, 10)
        want = sorted(sorted(arr, key=lambda a: (abs(a - x), a))[:k])
        assert Solution().findClosestElements(arr, k, x) == want, (arr, k, x)
