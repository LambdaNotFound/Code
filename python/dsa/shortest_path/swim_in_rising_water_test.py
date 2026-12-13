"""
Unit tests for swim_in_rising_water.py — Swim in Rising Water (LeetCode 778)
"""

import random

import pytest

from dsa.shortest_path.swim_in_rising_water import Solution

METHODS = ["swimInWater", "swimInWaterDFS", "swimInWaterDijkstra"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("grid, want", [
    # LeetCode examples
    ([[0, 2], [1, 3]], 3),
    ([[0, 1, 2, 3, 4], [24, 23, 22, 21, 5], [12, 13, 14, 15, 16], [11, 17, 18, 19, 20], [10, 9, 8, 7, 6]], 16),
    # 1x1 grid, already at destination
    ([[0]], 0),
    # (0,0)→(1,0)→(1,1): max(0,1,2) = 2
    ([[0, 3], [1, 2]], 2),
    # around the peak: (0,0)→(1,0)→(2,0)→(2,1)→(2,2): max(0,6,5,4,3) = 6
    ([[0, 7, 1], [6, 8, 2], [5, 4, 3]], 6),
    # (0,0)→(0,1)→(0,2)→(1,2)→(2,2): max(0,1,2,4,5) = 5
    ([[0, 1, 2], [3, 8, 4], [7, 6, 5]], 5),
    # sorted: the answer is the bottom-right cell
    ([[0, 1, 2], [3, 4, 5], [6, 7, 8]], 8),
    # reverse sorted: the start itself is the highest
    ([[8, 7, 6], [5, 4, 3], [2, 1, 0]], 8),
])
def test_swim_in_water(method, grid, want):
    assert getattr(Solution(), method)([row[:] for row in grid]) == want


def swim_in_water_brute(grid):
    """Flood from (0, 0) at t = 0, 1, 2, ... until the flood reaches (n-1, n-1)."""
    n = len(grid)
    t = grid[0][0]
    while True:
        seen, stack = {(0, 0)}, [(0, 0)]
        while stack:
            r, c = stack.pop()
            for nr, nc in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
                if 0 <= nr < n and 0 <= nc < n and (nr, nc) not in seen and grid[nr][nc] <= t:
                    seen.add((nr, nc))
                    stack.append((nr, nc))
        if (n - 1, n - 1) in seen:
            return t
        t += 1


def random_swim_grid(rng, n):
    """0..n²-1 shuffled into an n x n grid, as LeetCode promises."""
    cells = list(range(n * n))
    rng.shuffle(cells)
    return [cells[r * n:(r + 1) * n] for r in range(n)]


@pytest.mark.parametrize("method", METHODS)
def test_swim_in_water_matches_brute(method):
    rng = random.Random(778)
    for _ in range(200):
        grid = random_swim_grid(rng, rng.randint(1, 6))
        assert getattr(Solution(), method)(grid) == swim_in_water_brute(grid), grid


@pytest.mark.parametrize("method", METHODS)
def test_swim_in_water_large_input(method):
    # LeetCode's limit is n = 50; a DFS path through 2,500 cells would pass
    # Python's recursion limit if swimInWaterDFS recursed.
    rng = random.Random(50)
    grid = random_swim_grid(rng, 50)
    assert getattr(Solution(), method)(grid) == swim_in_water_brute(grid)
