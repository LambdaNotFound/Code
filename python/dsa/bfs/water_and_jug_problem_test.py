"""
Unit tests for water_and_jug_problem.py — LeetCode 365: Water and Jug Problem
"""

import pytest

from dsa.bfs.water_and_jug_problem import Solution


@pytest.mark.parametrize("x, y, target, want", [
    # same cases as Test_canMeasureWater in go/dsa/bfs/bfs_test.go
    (3, 5, 4, True),
    (2, 6, 5, False),
    (1, 2, 3, True),
    (3, 5, 0, True),
    (3, 5, 3, True),
    (3, 5, 5, True),
    (3, 5, 9, False),  # more than both jugs hold
    (4, 4, 4, True),
    (3, 5, 8, True),   # both jugs full
    (2, 4, 3, False),
])
def test_canMeasureWater(x, y, target, want):
    assert Solution().canMeasureWater(x, y, target) is want
