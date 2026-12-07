"""
Unit tests for largest_island.py — LeetCode 827
"""

import pytest

from dsa.dfs.largest_island import Solution


@pytest.mark.parametrize("grid, want", [
    # same cases as Test_largestIsland in go/dsa/dfs/largest_island_test.go
    ([[1, 0], [0, 1]], 3),                                  # LeetCode 1
    ([[1, 1], [1, 1]], 4),                                  # LeetCode 3: nothing to flip
    ([[0, 0], [0, 0]], 1),
    ([[1, 0, 1], [0, 0, 0], [1, 0, 1]], 3),
    ([[1, 1, 0, 1, 1], [1, 1, 0, 1, 1], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0]], 9),
    ([[1]], 1),
    ([[0]], 1),
    ([[1, 1], [1, 0]], 4),                                  # LeetCode 2
    ([[1, 1, 1], [1, 0, 1], [1, 1, 1]], 9),                 # the ring counts once, not 4 times
    ([[1, 0, 1, 0], [1, 0, 1, 0], [1, 1, 1, 0], [0, 0, 0, 1]], 9),
])
def test_largestIsland(grid, want):
    assert Solution().largestIsland(grid) == want


def test_largestIsland_one_island_at_leetcodes_limit():
    # 500 × 500 with one water cell: an island of 249,999 cells to flood fill
    grid = [[1] * 500 for _ in range(500)]
    grid[250][250] = 0
    assert Solution().largestIsland(grid) == 250_000
