"""
Unit tests for number_of_islands.py — LeetCode 463
"""

import pytest

from dsa.dfs.number_of_islands import Solution

METHODS = ["islandPerimeter", "islandPerimeterClaude"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("grid, want", [
    # same cases as Test_islandPerimeter in go/dsa/dfs/island_perimeter_test.go
    ([[0, 1, 0, 0], [1, 1, 1, 0], [0, 1, 0, 0], [1, 1, 0, 0]], 16),  # LeetCode 1
    ([[1]], 4),                                                       # LeetCode 2
    ([[0, 0], [0, 0]], 0),
    ([[1, 1, 1]], 8),
    ([[1, 1], [1, 1]], 8),
    ([[1, 0]], 4),                                                    # LeetCode 3
    ([[0, 0, 0], [0, 1, 0], [0, 0, 0]], 4),
    ([[1, 0], [1, 1]], 8),
])
def test_islandPerimeter(method, grid, want):
    assert getattr(Solution(), method)(grid) == want


@pytest.mark.parametrize("method", METHODS)
def test_islandPerimeter_full_grid(method):
    # LeetCode's largest grid, all land: 4 × 100 sides
    assert getattr(Solution(), method)([[1] * 100 for _ in range(100)]) == 400
