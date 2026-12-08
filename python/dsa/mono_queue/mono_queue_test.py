"""
Unit tests for mono_queue.py — LeetCode 239, 1438
"""

import random

import pytest

from dsa.mono_queue.mono_queue import Solution

LONGEST_METHODS = ["longestSubarray", "longestSubarrayNaive"]


@pytest.mark.parametrize("nums, k, want", [
    # same cases as Test_maxSlidingWindow in go/dsa/mono_queue/mono_queue_test.go
    ([1, 3, -1, -3, 5, 3, 6, 7], 3, [3, 3, 5, 5, 6, 7]),
    ([1], 1, [1]),
    ([4, 2, 5, 1], 4, [5]),
    ([3, 1, 2], 1, [3, 1, 2]),
    ([5, 5, 5, 5], 2, [5, 5, 5]),
    ([10, 9, 8, 7], 2, [10, 9, 8]),
    ([1, 2, 3, 4], 2, [2, 3, 4]),
])
def test_max_sliding_window(nums, k, want):
    assert Solution().maxSlidingWindow(nums, k) == want


def window_maxes(nums, k):
    """The max of every window of k, taken separately."""
    return [max(nums[i:i + k]) for i in range(len(nums) - k + 1)]


def test_max_sliding_window_matches_brute_force():
    rng = random.Random(239)
    for _ in range(500):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 30))]  # small values, so maxes repeat
        k = rng.randint(1, len(nums))
        assert Solution().maxSlidingWindow(nums, k) == window_maxes(nums, k), (nums, k)

    # LeetCode's limits: 10⁵ values in [-10⁴, 10⁴]
    nums = [rng.randint(-10_000, 10_000) for _ in range(100_000)]
    for k in (1, 100, 100_000):
        assert Solution().maxSlidingWindow(nums, k) == window_maxes(nums, k), k


@pytest.mark.parametrize("method", LONGEST_METHODS)
@pytest.mark.parametrize("nums, limit, want", [
    # LeetCode examples
    ([8, 2, 4, 7],              4,   2),
    ([10, 1, 2, 4, 7, 2],       5,   4),
    ([4, 2, 2, 2, 4, 4, 2, 2],  0,   3),
    # single element — always valid
    ([1],                        0,   1),
    # entire array fits within limit
    ([1, 2, 3, 4, 5],            4,   5),
    # no two adjacent elements fit (all diffs > limit)
    ([1, 5, 1, 5, 1],            3,   1),
    # identical elements, limit=0 → full array
    ([3, 3, 3, 3],               0,   4),
    # two elements within limit
    ([1, 100],                  99,   2),
    # two elements exceeding limit → 1
    ([1, 100],                  98,   1),
    # large window shrinks only at the boundary
    ([1, 3, 6, 10, 15],         5,    3),
    # Go's cases from Test_longestSubarray that the list above lacks
    ([1, 2, 3],                  0,   1),
    ([1, 3, 2, 4],              10,   4),
    ([1, 100, 1, 100],          99,   4),
])
def test_longest_subarray(method, nums, limit, want):
    assert getattr(Solution(), method)(nums, limit) == want


def test_longest_subarray_matches_naive():
    rng = random.Random(1438)
    for _ in range(500):
        # values 1..6, so most windows hold repeats of their max and min
        nums = [rng.randint(1, 6) for _ in range(rng.randint(1, 30))]
        limit = rng.randint(0, 5)
        assert Solution().longestSubarray(nums, limit) == Solution().longestSubarrayNaive(nums, limit), (nums, limit)
    nums = [rng.randint(1, 10**9) for _ in range(600)]  # LeetCode's value range
    assert Solution().longestSubarray(nums, 3 * 10**8) == Solution().longestSubarrayNaive(nums, 3 * 10**8)


def test_longest_subarray_largest_inputs():
    # LeetCode's 10⁵ values
    assert Solution().longestSubarray([10**9] * 100_000, 0) == 100_000
    assert Solution().longestSubarray(list(range(1, 100_001)), 999) == 1000  # any 1000 consecutive values
