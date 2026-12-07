"""
Unit tests for find_kth_largest.py — LeetCode 215
"""

import random

import pytest

from dsa.heap.find_kth_largest import Solution


@pytest.mark.parametrize("nums, k, want", [
    # same cases as Test_findKthLargest in go/dsa/heap/find_kth_largest_test.go
    ([3, 2, 1, 5, 6, 4],           2, 5),
    ([3, 2, 3, 1, 2, 4, 5, 5, 6],  4, 4),
    ([1, 2, 3],                    1, 3),
    ([1, 2, 3],                    3, 1),
    ([5, 5, 5, 5],                 2, 5),
    ([-1, -2, -3],                 1, -1),
    ([7],                          1, 7),
    ([-5, 3, 0, -1, 2],            2, 2),
])
def test_find_kth_largest(nums, k, want):
    assert Solution().findKthLargest(nums, k) == want


def test_find_kth_largest_matches_sorting():
    rng = random.Random(215)
    for _ in range(200):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 20))]
        ascending = sorted(nums)
        for k in range(1, len(nums) + 1):
            assert Solution().findKthLargest(nums, k) == ascending[-k], (nums, k)
    big = [i % 20_001 - 10_000 for i in range(100_000)]  # LeetCode's 10⁵ numbers
    assert Solution().findKthLargest(big, 1) == 10_000
