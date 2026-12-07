"""
Unit tests for combination_sum.py — LeetCode 39 and 377
"""

import random

import pytest

from dsa.dp.combination_sum import Solution


@pytest.mark.parametrize("candidates, target, want", [
    # same cases as Test_combinationSum in go/dsa/dp/combination_sum_test.go
    ([2, 3, 6, 7], 7, [[2, 2, 3], [7]]),
    ([2, 3],       6, [[2, 2, 2], [3, 3]]),
    ([2],          3, []),
    ([3],          9, [[3, 3, 3]]),
    ([1, 2],       3, [[1, 1, 1], [1, 2]]),
])
def test_combination_sum(candidates, target, want):
    got = Solution().combinationSum(candidates, target)
    assert sorted(sorted(combo) for combo in got) == sorted(want)


SUM4 = ["combinationSum4", "combinationSum4Memoization"]


@pytest.mark.parametrize("method", SUM4)
@pytest.mark.parametrize("nums, target, want", [
    # same cases as Test_combinationSum4 in go/dsa/dp/combination_sum_test.go
    ([1, 2, 3],      4,    7),
    ([9],            3,    0),
    ([1],            3,    1),
    ([1, 2],         3,    3),
    ([1, 2],         0,    1),  # outside LeetCode's constraints, kept as the base case
    ([3],            3,    1),
    ([1, 2, 3],      3,    4),
    ([3, 33, 333],   1000, 0),  # LeetCode's largest target; 1000 isn't a multiple of 3
])
def test_combination_sum4(method, nums, target, want):
    assert getattr(Solution(), method)(nums, target) == want


def test_combination_sum4_versions_agree():
    rng = random.Random(377)
    for _ in range(200):
        nums = rng.sample(range(1, 13), rng.randint(1, 4))  # distinct, as LeetCode's are
        target = rng.randint(1, 30)
        assert Solution().combinationSum4(nums, target) == Solution().combinationSum4Memoization(nums, target)


def test_combination_sum4_memoization_depth():
    # with a 1 in nums each call nests one deeper per number: 300 stays inside
    # Python 3.10's measured limit of 496, with room for pytest's own frames
    assert Solution().combinationSum4Memoization([1], 300) == 1
    assert Solution().combinationSum4Memoization([1, 2], 300) == Solution().combinationSum4([1, 2], 300)
