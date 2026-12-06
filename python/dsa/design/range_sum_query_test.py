"""
Unit tests for range_sum_query.py — LeetCode 303
"""

import random

import pytest

from dsa.design.range_sum_query import NumArray


@pytest.mark.parametrize("nums, queries", [
    # same cases as Test_NumArray in go/dsa/design/range_sum_query_test.go:
    # (left, right, want)
    ([-2, 0, 3, -5, 2, -1], [(0, 2, 1), (2, 5, -1), (0, 5, -3)]),
    ([7],                   [(0, 0, 7)]),
    ([0, 0, 0],             [(0, 2, 0), (1, 1, 0)]),
    ([1, 2, 3, 4, 5],       [(0, 4, 15), (0, 0, 1), (4, 4, 5), (1, 3, 9)]),

    ([100_000] * 10_000,    [(0, 9_999, 1_000_000_000)]),  # LeetCode's limits
])
def test_sumRange(nums, queries):
    na = NumArray(nums)
    for left, right, want in queries:
        assert na.sumRange(left, right) == want, (left, right)


def test_matches_sum():
    rng = random.Random(303)
    nums = [rng.randrange(-100, 101) for _ in range(200)]
    na = NumArray(nums)
    for _ in range(500):
        left = rng.randrange(len(nums))
        right = rng.randrange(left, len(nums))
        assert na.sumRange(left, right) == sum(nums[left : right + 1])
