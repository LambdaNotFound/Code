"""
Unit tests for shortest_path_to_get_food.py — LeetCode 1730: Shortest Path to Get Food
"""

import random

import pytest

from dsa.bfs.shortest_path_to_get_food import Solution


def _solve(rows: list[str]) -> int:
    return Solution().getFood([list(row) for row in rows])


@pytest.mark.parametrize("rows, want", [
    # LeetCode examples
    (["XXXXXX", "X*OOOX", "XOO#OX", "XXXXXX"], 3),
    (["XXXXX", "X*XOX", "XOX#X", "XXXXX"], -1),
    (["XXXXXXXX", "X*OXO#OX", "XOOXOOXX", "XOOOO#OX", "XXXXXXXX"], 6),  # the closest of two

    (["*#"], 1),
    (["*OO"], -1),
    (["*"], -1),
    (["*X", "X#"], -1),  # diagonals don't count
    (["*" + "O" * 199] + ["O" * 200] * 198 + ["O" * 199 + "#"], 398),  # largest open grid
])
def test_getFood(rows, want):
    assert _solve(rows) == want


def _by_relaxation(rows: list[str]) -> int:
    """Relaxes every edge until no distance changes, with no queue."""
    cells = {(r, c): v for r, row in enumerate(rows) for c, v in enumerate(row) if v != 'X'}
    dist = {p: 0 if v == '*' else float('inf') for p, v in cells.items()}
    changed = True
    while changed:
        changed = False
        for r, c in cells:
            best = min(dist.get(p, float('inf')) for p in ((r, c + 1), (r + 1, c), (r - 1, c), (r, c - 1))) + 1
            if best < dist[r, c]:
                dist[r, c], changed = best, True
    best = min((dist[p] for p, v in cells.items() if v == '#'), default=float('inf'))
    return -1 if best == float('inf') else best


def test_getFood_matches_relaxation():
    rng = random.Random(1730)
    for _ in range(2000):
        rows, cols = rng.randint(1, 6), rng.randint(1, 6)
        grid = [[rng.choice("OOOOXXX#") for _ in range(cols)] for _ in range(rows)]
        grid[rng.randrange(rows)][rng.randrange(cols)] = '*'
        cells = ["".join(row) for row in grid]
        assert _solve(cells) == _by_relaxation(cells), cells
