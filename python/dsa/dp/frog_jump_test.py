"""
Unit tests for frog_jump.py — LeetCode 403
"""

import random

import pytest

from dsa.dp.frog_jump import Solution

METHODS = ["canCross", "canCrossBFS", "canCrossDFS"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("stones, want", [
    # same cases as Test_canCross in go/dsa/dp/frog_jump_test.go
    ([0, 1, 3, 5, 6, 8, 12, 17],     True),   # jumps 1, 2, 2, 3, 4, 5
    ([0, 1, 2, 3, 4, 8, 9, 11],      False),  # 4 → 8 needs 4, after a jump of 1
    ([0, 1],                         True),
    ([0, 2],                         False),  # the first jump must be 1
    ([0, 2, 3],                      False),
    ([0, 1, 3, 6, 10, 15],           True),   # 1, 2, 3, 4, 5
    ([0, 1, 3, 6, 10, 13, 15],       True),   # 1, 2, 3, 4, 3, 2
    ([0, 1, 3, 6, 10, 15, 16],       False),  # can't slow from 5 to 1
    ([0, 1, 1000],                   False),
    ([0, 1, 3, 4],                   True),   # only by slowing down: 1, 2, then 1
    ([0, 1, 3, 6, 8],                True),   # 1, 2, 3, then 2; 15 above is also a jump of 5
])
def test_can_cross(method, stones, want):
    assert getattr(Solution(), method)(stones) is want


def test_can_cross_versions_agree():
    rng = random.Random(403)
    for _ in range(300):
        stones = [0]
        while len(stones) < rng.randint(2, 13):
            stones.append(stones[-1] + rng.randint(1, 4))
        want = Solution().canCross(stones)
        for method in METHODS:
            assert getattr(Solution(), method)(stones) == want, (method, stones)


@pytest.mark.parametrize("method", ["canCross", "canCrossBFS"])
def test_can_cross_largest_inputs(method):
    # LeetCode's most stones, 2000: consecutive stones admit the most jump
    # sizes, and triangular ones need a faster jump every time. The DFS is
    # capped by Python's recursion limit and has its own test below.
    assert getattr(Solution(), method)(list(range(2000))) is True
    assert getattr(Solution(), method)([i * (i + 1) // 2 for i in range(2000)]) is True


def test_can_cross_dfs_depth():
    # triangular stones force a jump onto every stone, one nested call each:
    # 300 stays inside Python 3.10's measured limit of 497
    assert Solution().canCrossDFS([i * (i + 1) // 2 for i in range(300)]) is True
    # consecutive stones have shortcuts, which the longest-jump-first order finds
    assert Solution().canCrossDFS(list(range(2000))) is True
