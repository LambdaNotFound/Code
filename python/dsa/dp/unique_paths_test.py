"""
Unit tests for unique_paths.py — LeetCode 62 and 64
"""

import copy
import math
import random

import pytest

from dsa.dp.unique_paths import Solution

PATHS = ["uniquePaths", "uniquePaths2D"]
MIN_SUM = ["minPathSum", "minPathSumNaive", "minPathSumBottomUp"]


@pytest.mark.parametrize("method", PATHS)
@pytest.mark.parametrize("m, n, want", [
    # same cases as Test_uniquePaths in go/dsa/dp/unique_paths_test.go
    (3, 7, 28),
    (3, 2, 3),
    (1, 5, 1),
    (5, 1, 1),
    (1, 1, 1),
    (2, 2, 2),
    (3, 3, 6),
    (7, 3, 28),
])
def test_unique_paths(method, m, n, want):
    assert getattr(Solution(), method)(m, n) == want


def test_unique_paths_matches_binomial():
    # a path is m-1 downs among m+n-2 moves
    for m in range(1, 18):
        for n in range(1, 18):
            want = math.comb(m + n - 2, m - 1)
            for method in PATHS:
                assert getattr(Solution(), method)(m, n) == want, (method, m, n)
    assert Solution().uniquePaths(23, 12) == 193_536_720  # C(33, 11)


@pytest.mark.parametrize("method", MIN_SUM)
@pytest.mark.parametrize("grid, want", [
    # same cases as Test_minPathSum in go/dsa/dp/unique_paths_test.go
    ([[1, 3, 1], [1, 5, 1], [4, 2, 1]], 7),
    ([[1, 2, 3], [4, 5, 6]],            12),
    ([[5]],                             5),
    ([[1, 2, 3]],                       6),
    ([[1], [2], [3]],                   6),
    ([[0, 0], [0, 0]],                  0),
])
def test_min_path_sum(method, grid, want):
    # minPathSumBottomUp writes path sums into the grid, so each call gets a copy
    assert getattr(Solution(), method)(copy.deepcopy(grid)) == want


@pytest.mark.parametrize("grid, want", [
    # same cases as Test_minPathSumDiagonally in go/dsa/dp/unique_paths_test.go
    ([[1, 3, 1], [1, 5, 1], [4, 2, 1]], 5),
    ([[1, 2, 3], [4, 5, 6]],            9),
    ([[5]],                             5),
    ([[1, 2, 3]],                       6),
    ([[1], [2], [3]],                   6),
    ([[0, 0], [0, 0]],                  0),
])
def test_min_path_sum_diagonally(grid, want):
    assert Solution().minPathSumDiagonally(grid) == want


def test_min_path_sum_versions_agree():
    rng = random.Random(64)
    for _ in range(200):
        cols = rng.randint(1, 6)
        grid = [[rng.randint(0, 9) for _ in range(cols)] for _ in range(rng.randint(1, 6))]
        want = Solution().minPathSumNaive(grid)
        assert Solution().minPathSum(grid) == want, grid
        assert Solution().minPathSumBottomUp(copy.deepcopy(grid)) == want, grid
        assert Solution().minPathSumDiagonally(grid) <= want, grid  # diagonal steps only help


def test_min_path_sum_bottom_up_overwrites_the_grid():
    grid = [[1, 2], [3, 4]]
    Solution().minPathSumBottomUp(grid)
    assert grid == [[1, 3], [4, 7]]


def test_min_path_sum_largest_grid():
    # LeetCode's largest grid, 200 × 200
    ones = [[1] * 200 for _ in range(200)]
    assert Solution().minPathSum(ones) == 399  # every path visits 399 cells
    grid = [[(i * 7 + j * 13) % 201 for j in range(200)] for i in range(200)]
    assert Solution().minPathSumBottomUp(copy.deepcopy(grid)) == Solution().minPathSum(grid)
