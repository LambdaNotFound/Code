"""
Unit tests for pacific_atlantic.py — LeetCode 417: Pacific Atlantic Water Flow
"""

import pytest

from dsa.bfs.pacific_atlantic import Solution

METHODS = ["pacificAtlanticDFS", "pacificAtlanticBFS"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("heights, want", [
    # same cases as Test_pacificAtlantic in go/dsa/bfs/pacific_atlantic_test.go
    (
        [
            [1, 2, 2, 3, 5],
            [3, 2, 3, 4, 4],
            [2, 4, 5, 3, 1],
            [6, 7, 1, 4, 5],
            [5, 1, 1, 2, 4],
        ],
        [[0, 4], [1, 3], [1, 4], [2, 2], [3, 0], [3, 1], [4, 0]],
    ),
    ([[1]], [[0, 0]]),
    ([[1, 1], [1, 1]], [[0, 0], [0, 1], [1, 0], [1, 1]]),
    ([[1, 2, 3], [4, 5, 6], [7, 8, 9]], [[0, 2], [1, 2], [2, 0], [2, 1], [2, 2]]),
    ([], []),

    ([[]], []),
])
def test_pacificAtlantic(method, heights, want):
    assert sorted(getattr(Solution(), method)(heights)) == want


@pytest.mark.parametrize("method", METHODS)
def test_pacificAtlantic_largest_grid(method):
    # flat, so every cell reaches both oceans; a recursive DFS would go too deep
    got = getattr(Solution(), method)([[1] * 200 for _ in range(200)])
    assert len(got) == 40_000
