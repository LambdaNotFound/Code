"""
Unit tests for longest_increasing_path.py — LeetCode 329
"""

import random

import pytest

from dsa.topological_sort.longest_increasing_path import Solution

METHODS = ["longestIncreasingPath", "longestIncreasingPathMemoization"]


def longest_increasing_path_brute(matrix: list[list[int]]) -> int:
    """Try every strictly increasing path from every cell, with no memo.
    Exponential, so only for small grids."""
    m, n = len(matrix), len(matrix[0])

    def walk(r: int, c: int) -> int:
        best = 1
        for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nr, nc = r + dr, c + dc
            if 0 <= nr < m and 0 <= nc < n and matrix[nr][nc] > matrix[r][c]:
                best = max(best, 1 + walk(nr, nc))
        return best

    return max(walk(r, c) for r in range(m) for c in range(n))


def snake(m: int, n: int) -> list[list[int]]:
    """Number the cells along a snake, row by row, turning at each end:
    one increasing path through all m·n cells."""
    return [[i * n + (j if i % 2 == 0 else n - 1 - j) for j in range(n)] for i in range(m)]


def deep_path(m: int, n: int) -> list[list[int]]:
    """Number the cells along one path: row 0 left to right, down the last
    column, back along the bottom row, then a snake up through the rest.
    From each cell the next one is the first larger neighbour in the order
    the memo version tries (right, down, left, up), so its recursion
    follows the whole path: m·n calls deep."""
    cells = [(0, j) for j in range(n)] + [(i, n - 1) for i in range(1, m)]
    cells += [(m - 1, j) for j in range(n - 2, -1, -1)]
    for k, i in enumerate(range(m - 2, 0, -1)):
        cells += [(i, j) for j in (range(n - 1) if k % 2 == 0 else range(n - 2, -1, -1))]
    assert sorted(cells) == [(i, j) for i in range(m) for j in range(n)]
    matrix = [[0] * n for _ in range(m)]
    for v, (i, j) in enumerate(cells):
        matrix[i][j] = v
    return matrix


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("matrix, want", [
    # same cases as Test_longestIncreasingPath in go/dsa/topological_sort/longest_increasing_path_test.go
    ([[9, 9, 4], [6, 6, 8], [2, 1, 1]], 4),
    ([[3, 4, 5], [3, 2, 6], [2, 2, 1]], 4),
    ([[1]], 1),
    ([[7, 7], [7, 7]], 1),  # strictly increasing: equal cells don't chain
    ([[1, 2, 3, 2, 1]], 3),
    ([[5], [4], [3], [4]], 3),
    ([[0, 2**31 - 1]], 2),
    # the path turns corners: 1 2 3 4 5 6 7 8 9 spirals in
    ([[1, 2, 3], [8, 9, 4], [7, 6, 5]], 9),
], ids=["leetcode_example1", "leetcode_example2", "leetcode_example3", "all_equal",
        "single_row", "single_column", "max_values", "spiral"])
def test_longestIncreasingPath(method, matrix, want):
    assert getattr(Solution(), method)(matrix) == want


def test_longestIncreasingPath_matches_brute():
    rng = random.Random(5)
    sol = Solution()
    for _ in range(3000):
        rows, cols, top = rng.randint(1, 4), rng.randint(1, 4), rng.randint(0, 19)
        matrix = [[rng.randint(0, top) for _ in range(cols)] for _ in range(rows)]
        want = longest_increasing_path_brute(matrix)
        for method in METHODS:
            assert getattr(sol, method)(matrix) == want, (method, matrix)


def test_longestIncreasingPath_large_inputs():
    m, n = 200, 200  # LeetCode's limits
    sol = Solution()
    assert sol.longestIncreasingPath(snake(m, n)) == m * n
    assert sol.longestIncreasingPath(deep_path(m, n)) == m * n
    # value i + j: every step right or down climbs, so m + n - 1 cells
    assert sol.longestIncreasingPath([[i + j for j in range(n)] for i in range(m)]) == m + n - 1
    assert sol.longestIncreasingPath([[2**31 - 1] * n for _ in range(m)]) == 1

    # the memo version's recursion follows deep_path to the end, and Python
    # stops near 1000 calls: 300 cells only
    assert sol.longestIncreasingPathMemoization(deep_path(15, 20)) == 300
    rng = random.Random(6)
    grid = [[rng.randint(0, 2**31 - 1) for _ in range(n)] for _ in range(m)]
    assert sol.longestIncreasingPathMemoization(grid) == sol.longestIncreasingPath(grid)


def test_longestIncreasingPathMemoization_recursion_limit():
    # the reason longestIncreasingPath is the one to submit
    with pytest.raises(RecursionError):
        Solution().longestIncreasingPathMemoization(deep_path(40, 40))
