"""
Unit tests for shortest_path_with_obstacles_elimination_alt.py — LeetCode 1293:
Shortest Path in a Grid with Obstacles Elimination
"""

import pytest

from dsa.bfs.shortest_path_with_obstacles_elimination_alt import Solution

# Two walls force a path along each row in turn, right, left, then right.
ZIGZAG = [
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 0],
    [0, 0, 0, 0, 0],
    [0, 1, 1, 1, 1],
    [0, 0, 0, 0, 0],
]


@pytest.mark.parametrize("grid, k, want", [
    # same cases as Test_shortestPathAlt in
    # go/dsa/bfs/shortest_path_with_obstacles_elimination_alt_test.go
    ([[0, 0, 0], [1, 1, 0], [0, 0, 0], [0, 1, 1], [0, 0, 0]], 1, 6),
    ([[0, 1, 1], [1, 1, 1], [1, 0, 0]],   1, -1),
    ([[0]],                               0, 0),
    ([[0, 0, 0], [0, 0, 0], [0, 0, 0]],   0, 4),
    ([[0, 1, 0], [0, 1, 0], [0, 0, 0]],   1, 4),
    (ZIGZAG,                              0, 16),
    ([list(col) for col in zip(*ZIGZAG)], 0, 16),  # vertical walls: must go up
    # reaching (1,1) over an obstacle takes as many steps as going around it,
    # but column 2 needs the elimination that going around keeps
    ([[0, 1, 1, 0], [0, 0, 1, 0]],        1, 4),
])
def test_shortestPathAlt(grid, k, want):
    assert Solution().shortestPathAlt(grid, k) == want
