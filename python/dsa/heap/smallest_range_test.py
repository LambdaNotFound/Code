"""
Unit tests for smallest_range.py — LeetCode 632
"""

import bisect
import random

import pytest

from dsa.heap.smallest_range import Solution


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_smallestRange in go/dsa/heap/smallest_range_test.go
    ([[4, 10, 15, 24, 26], [0, 9, 12, 20], [5, 18, 22, 30]], [20, 24]),
    ([[1, 2, 3]],                                          [1, 1]),
    ([[2], [4]],                                           [2, 4]),
    ([[1], [1]],                                           [1, 1]),
    ([[1, 5], [3, 7]],                                     [1, 3]),
    ([[1, 2, 3], [1, 4, 5], [1, 6, 7]],                    [1, 1]),
])
def test_smallest_range(nums, want):
    assert Solution().smallestRange(nums) == want


def smallest_range_brute_force(nums: list[list[int]]) -> list[int]:
    """Every [a, b] from the lists' values that touches every list; narrowest, then smallest a."""
    values = sorted({v for row in nums for v in row})

    def covers(a, b):
        return all(bisect.bisect_left(row, a) < len(row) and row[bisect.bisect_left(row, a)] <= b for row in nums)

    return min(([a, b] for a in values for b in values if a <= b and covers(a, b)),
               key=lambda r: (r[1] - r[0], r[0]))


def test_smallest_range_matches_brute_force():
    rng = random.Random(632)
    for _ in range(300):
        nums = [sorted(rng.randint(-10, 10) for _ in range(rng.randint(1, 5))) for _ in range(rng.randint(1, 4))]
        assert Solution().smallestRange(nums) == smallest_range_brute_force(nums), nums
