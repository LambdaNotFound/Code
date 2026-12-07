"""
Unit tests for median_finder_sliding_window.py — LeetCode 480
"""

import random

import pytest

from dsa.heap.median_finder_sliding_window import Solution

METHODS = ["medianSlidingWindow", "medianSlidingWindowInsertion"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("nums, k, want", [
    # same cases as Test_medianSlidingWindow in go/dsa/heap/heap_test.go
    ([1, 3, -1, -3, 5, 3, 6, 7], 3, [1, -1, -1, 3, 5, 6]),
    ([5, 3, 1, 2, 4],            1, [5, 3, 1, 2, 4]),
    ([1, 2, 3, 4],               2, [1.5, 2.5, 3.5]),
    ([3, 1, 2, 4],               4, [2.5]),
    ([5, 5, 5, 5],               2, [5, 5, 5]),
    ([2, 1],                     2, [1.5]),
    ([-7, -1, -5, -2],           3, [-5, -2]),
    ([1, 1, 1, 1, 1],            3, [1, 1, 1]),
])
def test_median_sliding_window(method, nums, k, want):
    assert getattr(Solution(), method)(nums, k) == want


def test_median_sliding_window_matches_naive():
    # many duplicates, so removals often match the other half's top
    rng = random.Random(480)
    for _ in range(300):
        nums = [rng.randint(0, 4) for _ in range(rng.randint(1, 15))]
        k = rng.randint(1, len(nums))
        assert Solution().medianSlidingWindow(nums, k) == Solution().medianSlidingWindowInsertion(nums, k), (nums, k)


def test_median_sliding_window_largest_input():
    # LeetCode's 10⁵ numbers at the top of the int32 range, window 5 × 10⁴:
    # each window holds consecutive values, so its median is known
    n, k = 100_000, 50_000
    nums = [2_147_483_647 - n + i for i in range(n)]
    got = Solution().medianSlidingWindow(nums, k)
    assert got == [nums[i] + (k - 1) / 2 for i in range(n - k + 1)]
