"""
Unit tests for jump_game.py — LeetCode 55 and 45
"""

import random

import pytest

from dsa.dp.jump_game import Solution

CAN_JUMP = ["canJump", "canJumpGreedy"]


@pytest.mark.parametrize("method", CAN_JUMP)
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_canJump in go/dsa/dp/jump_game_test.go
    ([2, 3, 1, 1, 4], True),
    ([3, 2, 1, 0, 4], False),
    ([0],             True),
    ([1, 0],          True),
    ([0, 1],          False),
    ([5, 0, 0, 0, 0], True),
    ([1, 1, 1, 1, 1], True),
    ([1, 0, 1, 0],    False),
    ([2, 0, 0],       True),
])
def test_can_jump(method, nums, want):
    assert getattr(Solution(), method)(nums) is want


def test_can_jump_versions_agree():
    rng = random.Random(55)
    for _ in range(300):
        nums = [rng.randint(0, 3) for _ in range(rng.randint(1, 15))]
        assert Solution().canJump(nums) == Solution().canJumpGreedy(nums), nums


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_jump in go/dsa/dp/jump_game_test.go
    ([2, 3, 1, 1, 4], 2),
    ([2, 3, 0, 1, 4], 2),
    ([0],             0),
    ([1, 0],          1),
    ([5, 0, 0, 0, 0], 1),
    ([1, 1, 1, 1, 1], 4),
])
def test_jump(nums, want):
    assert Solution().jump(nums) == want


def test_jump_game_largest_inputs():
    # LeetCode's longest arrays, 10⁴ elements
    ones = [1] * 10_000
    assert Solution().canJump(ones) and Solution().canJumpGreedy(ones)
    assert Solution().jump(ones) == 9_999
    stuck = [0] * 10_000
    assert not Solution().canJump(stuck) and not Solution().canJumpGreedy(stuck)
    # jumps of 100 keep 45's table at 10⁶ steps; at LeetCode's 1000 it is 10⁷
    assert Solution().jump([100] * 10_000) == 100  # ceil(9999 / 100)
