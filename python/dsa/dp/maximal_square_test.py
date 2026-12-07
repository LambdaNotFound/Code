"""
Unit tests for maximal_square.py — LeetCode 221
"""

import random

import pytest

from dsa.dp.maximal_square import Solution


def matrix_of(*rows: str) -> list[list[str]]:
    return [list(row) for row in rows]


@pytest.mark.parametrize("matrix, want", [
    # same cases as Test_maximalSquare in go/dsa/dp/maximal_square_test.go
    (matrix_of("10100", "10111", "11111", "10010"), 4),
    (matrix_of("01", "10"),                         1),
    (matrix_of("0"),                                0),
    (matrix_of("1"),                                1),
    (matrix_of("111", "111", "111"),                9),
    (matrix_of("1111"),                             1),
    (matrix_of("1", "1", "1", "1"),                 1),
    (matrix_of("110", "110", "000"),                4),
])
def test_maximal_square(matrix, want):
    assert Solution().maximalSquare(matrix) == want


def test_maximal_square_matches_brute_force():
    rng = random.Random(221)
    for _ in range(200):
        m, n = rng.randint(1, 6), rng.randint(1, 6)
        matrix = [[rng.choice("011") for _ in range(n)] for _ in range(m)]
        side = max(
            (k for r in range(m) for c in range(n) for k in range(1, min(m - r, n - c) + 1)
             if all(matrix[i][j] == "1" for i in range(r, r + k) for j in range(c, c + k))),
            default=0,
        )
        assert Solution().maximalSquare(matrix) == side * side, matrix


def test_maximal_square_largest_input():
    # LeetCode's largest matrix, 300 × 300, all 1s but one corner
    matrix = [["1"] * 300 for _ in range(300)]
    matrix[0][0] = "0"
    assert Solution().maximalSquare(matrix) == 299 * 299
