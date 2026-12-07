"""
Unit tests for knapsack.py — LeetCode 53, 152, 416 and 494
"""

import itertools
import random

import pytest

from dsa.dp.knapsack import Solution

PARTITION = ["canPartition", "canPartitionMemoization", "canPartitionBitset"]
TARGET_SUM = ["findTargetSumWays", "findTargetSumWaysMemoization"]


@pytest.mark.parametrize("method", ["maxSubArray", "maxSubArrayAlt"])
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_maxSubArray in go/dsa/dp/knapsack_test.go
    ([-2, 1, -3, 4, -1, 2, 1, -5, 4], 6),
    ([1],                             1),
    ([5, 4, -1, 7, 8],                23),
    ([-3, -1, -2],                    -1),
    ([-5],                            -5),
    ([-1, 2],                         2),
    ([3, 3, 3],                       9),
    ([2, -1, 2, -1, 3],               5),
])
def test_max_sub_array(method, nums, want):
    assert getattr(Solution(), method)(nums) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_maxProduct in go/dsa/dp/knapsack_test.go
    ([2, 3, -2, 4],      6),
    ([-2, 0, -1],        0),
    ([5],                5),
    ([-3],               -3),
    ([1, 2, 3, 4],       24),
    ([-2, -3],           6),
    ([3, -1, 4, 0, 2],   4),
    ([-1, -2, -3, -4],   24),
    ([-1, -2, -3],       6),
])
def test_max_product(nums, want):
    assert Solution().maxProduct(nums) == want


def test_subarrays_match_brute_force():
    rng = random.Random(53)
    for _ in range(300):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 10))]
        spans = [nums[i:j] for i in range(len(nums)) for j in range(i + 1, len(nums) + 1)]
        assert Solution().maxSubArray(nums) == max(sum(span) for span in spans), nums
        assert Solution().maxSubArrayAlt(nums) == max(sum(span) for span in spans), nums
        assert Solution().maxProduct(nums) == max(_product(span) for span in spans), nums


def _product(values: list[int]) -> int:
    result = 1
    for v in values:
        result *= v
    return result


@pytest.mark.parametrize("method", PARTITION)
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_canPartition in go/dsa/dp/knapsack_test.go
    ([1, 5, 11, 5],      True),
    ([1, 2, 3, 5],       False),
    ([1, 2, 5],          False),
    ([4, 4],             True),
    ([1, 3],             False),
    ([1, 2, 3, 4, 5],    False),
    ([2, 2, 2, 2],       True),
    ([3, 3, 3, 4, 5],    True),
    ([1, 10],            False),
    ([3, 3, 3, 3, 4],    False),  # the memoized version revisits a cached (target, index)
])
def test_can_partition(method, nums, want):
    assert getattr(Solution(), method)(nums) is want


def test_can_partition_versions_agree():
    rng = random.Random(416)
    for _ in range(300):
        nums = [rng.randint(1, 10) for _ in range(rng.randint(1, 12))]
        want = Solution().canPartition(nums)
        for method in PARTITION:
            assert getattr(Solution(), method)(nums) is want, (method, nums)


@pytest.mark.parametrize("method", PARTITION)
def test_can_partition_largest_inputs(method):
    # LeetCode's limits: 200 numbers up to 100
    pairs = [2 * (1 + i % 50) for i in range(200)]  # four copies of 2..100
    assert getattr(Solution(), method)(pairs) is True
    # 199 × 98 + 100 = 19,602: half is odd, and every number is even
    assert getattr(Solution(), method)([100] + [98] * 199) is False


@pytest.mark.parametrize("method", TARGET_SUM)
@pytest.mark.parametrize("nums, target, want", [
    # same cases as Test_findTargetSumWays in go/dsa/dp/knapsack_test.go
    ([1, 1, 1, 1, 1], 3,  5),
    ([1],             1,  1),
    ([1],             -1, 1),
    ([1],             2,  0),
    ([1, 1],          0,  2),
    ([2, 3],          5,  1),
    ([2, 3],          -5, 1),
    ([1, 2, 1],       2,  2),
    ([0, 0, 1],       1,  4),  # +0 and -0 count separately: 2 × 2 × 1
])
def test_find_target_sum_ways(method, nums, target, want):
    assert getattr(Solution(), method)(nums, target) == want


def test_find_target_sum_ways_matches_every_sign():
    rng = random.Random(494)
    for _ in range(200):
        nums = [rng.randint(0, 6) for _ in range(rng.randint(1, 10))]
        target = rng.randint(-10, 10)
        want = sum(
            1 for signs in itertools.product((1, -1), repeat=len(nums))
            if sum(s * v for s, v in zip(signs, nums)) == target
        )
        for method in TARGET_SUM:
            assert getattr(Solution(), method)(nums, target) == want, (method, nums, target)


def test_find_target_sum_ways_largest_input():
    # LeetCode's limits: 20 numbers summing to at most 1000
    nums = [0, 0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 0, 1, 1, 2, 3, 5]
    want = Solution().findTargetSumWays(nums, 0)
    assert want > 0
    assert Solution().findTargetSumWaysMemoization(nums, 0) == want
