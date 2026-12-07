"""
Unit tests for jump_game.py — LeetCode 55 and 45
"""

import random
from collections import deque

import pytest

from dsa.dp.jump_game import Solution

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
def test_can_jump(nums, want):
    assert Solution().canJump(nums) is want


def jumps_bfs(nums: list[int]) -> list[int]:
    """The fewest jumps from index 0 to each index, by BFS, or -1 where none reaches."""
    dist = [-1] * len(nums)
    dist[0] = 0
    queue = deque([0])
    while queue:
        i = queue.popleft()
        for j in range(i + 1, min(i + nums[i], len(nums) - 1) + 1):
            if dist[j] == -1:
                dist[j] = dist[i] + 1
                queue.append(j)
    return dist


def test_jump_game_matches_bfs():
    rng = random.Random(55)
    for _ in range(300):
        nums = [rng.randint(0, 3) for _ in range(rng.randint(1, 15))]
        last = jumps_bfs(nums)[-1]
        assert Solution().canJump(nums) is (last != -1), nums
        if last != -1:
            assert Solution().jump(nums) == last, nums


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
    assert Solution().canJump(ones)
    assert Solution().jump(ones) == 9_999
    stuck = [0] * 10_000
    assert not Solution().canJump(stuck)
    # jumps of 100 keep 45's table at 10⁶ steps; at LeetCode's 1000 it is 10⁷
    assert Solution().jump([100] * 10_000) == 100  # ceil(9999 / 100)
