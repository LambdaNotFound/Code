"""
Unit tests for house_robber.py — LeetCode 198 and 213
"""

import itertools
import random

import pytest

from dsa.dp.house_robber import Solution


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_rob in go/dsa/dp/house_robber_test.go
    ([1, 2, 3, 1],     4),
    ([2, 7, 9, 3, 1],  12),
    ([5],              5),
    ([1, 9],           9),
    ([9, 1],           9),
    ([3, 3, 3, 3],     6),
    ([5, 1, 5, 1, 5],  15),
    ([1, 2, 3, 4, 5],  9),
])
def test_rob(nums, want):
    assert Solution().rob(nums) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_robII in go/dsa/dp/house_robber_test.go
    ([2, 3, 2],          3),
    ([1, 2, 3, 1],       4),
    ([1, 2, 3],          3),
    ([5, 5],             5),
    ([3, 8],             8),
    ([4, 4, 4, 4],       8),
    ([1, 3, 1, 3, 100],  103),
    ([7],                7),
])
def test_rob_ii(nums, want):
    assert Solution().robII(nums) == want


def test_rob_matches_brute_force():
    # every subset of houses with no two adjacent; in a circle, also not first and last
    rng = random.Random(198)
    for _ in range(200):
        nums = [rng.randint(0, 20) for _ in range(rng.randint(1, 10))]
        n = len(nums)
        line, circle = 0, 0
        for picks in itertools.product((False, True), repeat=n):
            if any(picks[i] and picks[i + 1] for i in range(n - 1)):
                continue
            total = sum(v for v, p in zip(nums, picks) if p)
            line = max(line, total)
            if n == 1 or not (picks[0] and picks[-1]):
                circle = max(circle, total)
        assert Solution().rob(nums) == line, nums
        assert Solution().robII(nums) == circle, nums
