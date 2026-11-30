"""
Unit tests for shortest_path_with_obstacles_elimination.py — LeetCode 1293:
Shortest Path in a Grid with Obstacles Elimination
"""

import pytest

from dsa.bfs.shortest_path_with_obstacles_elimination import Solution

# Two walls force a path along each row in turn, right, left, then right.
ZIGZAG = [
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 0],
    [0, 0, 0, 0, 0],
    [0, 1, 1, 1, 1],
    [0, 0, 0, 0, 0],
]
BLOCKED_CORNER = [[0, 1, 0, 0], [1, 1, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]


@pytest.mark.parametrize("grid, k, want", [
    # same cases as Test_shortestPath in
    # go/dsa/bfs/shortest_path_with_obstacles_elimination_test.go
    ([[0, 0, 0], [1, 1, 0], [0, 0, 0], [0, 1, 1], [0, 0, 0]], 1, 6),
    ([[0, 1, 1], [1, 1, 1], [1, 0, 0]], 1, -1),
    ([[0]],                             0, 0),
    ([[0, 0, 0], [0, 0, 0], [0, 0, 0]], 0, 4),
    ([[0, 0], [0, 0]],                  0, 2),
    ([[0, 1], [1, 0]],                  0, -1),
    ([[0, 1], [1, 0]],                  1, 2),
    # k >= m + n - 2: the early exit
    ([[0, 1, 1], [1, 1, 1], [1, 1, 0]], 4, 4),
    # one row, then one column
    ([[0, 1, 0, 0, 0]],                 0, -1),
    ([[0, 1, 0, 0, 0]],                 1, 4),
    ([[0], [1], [0], [0], [0]],         0, -1),
    ([[0], [1], [0], [0], [0]],         1, 4),
    # exactly one elimination is needed
    ([[0, 1, 0], [1, 1, 0], [0, 0, 0]], 0, -1),
    ([[0, 1, 0], [1, 1, 0], [0, 0, 0]], 1, 4),
    (BLOCKED_CORNER,                    1, 6),
    (BLOCKED_CORNER,                    2, 6),
    (ZIGZAG,                            0, 16),
    ([list(col) for col in zip(*ZIGZAG)], 0, 16),  # vertical walls: must go up
    (ZIGZAG,                            1, 8),

    # reaching (1,1) over an obstacle takes as many steps as going around it,
    # but column 2 needs the elimination that going around keeps
    ([[0, 1, 1, 0], [0, 0, 1, 0]],      1, 4),
])
def test_shortestPath(grid, k, want):
    assert Solution().shortestPath(grid, k) == want
