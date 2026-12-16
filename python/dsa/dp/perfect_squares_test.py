"""
Unit tests for perfect_squares.py — LeetCode 279: Perfect Squares
"""

import math
import random

import pytest

from dsa.dp.perfect_squares import Solution


@pytest.mark.parametrize("n, want", [
    # LeetCode examples
    (12, 3),   # 4+4+4
    (13, 2),   # 4+9

    # Perfect squares themselves cost 1
    (1,  1),
    (4,  1),
    (9,  1),
    (16, 1),
    (25, 1),

    # Two squares
    (2,  2),   # 1+1
    (5,  2),   # 1+4
    (10, 2),   # 1+9

    # Three squares
    (3,  3),   # 1+1+1
    (6,  3),   # 1+1+4
    (11, 3),   # 1+1+9

    # Four squares (Lagrange: numbers of the form 4^a(8b+7))
    (7,  4),
    (15, 4),
])
def test_numSquares(n, want):
    assert Solution().numSquares(n) == want


def _is_perfect_square(x: int) -> bool:
    return math.isqrt(x) ** 2 == x


@pytest.mark.parametrize("n, want_len", [
    # LeetCode examples
    (12, 3),   # e.g. [4, 4, 4]
    (13, 2),   # e.g. [4, 9]

    # Perfect squares themselves — one element equal to n
    (1,  1),
    (4,  1),
    (9,  1),
    (16, 1),
    (25, 1),

    # Two squares
    (2,  2),
    (5,  2),
    (10, 2),

    # Three squares
    (3,  3),
    (6,  3),
    (11, 3),

    # Four squares
    (7,  4),
    (15, 4),
])
def test_numSquaresWithList(n, want_len):
    result = Solution.numSquaresWithList(n)
    assert len(result) == want_len
    assert sum(result) == n
    assert all(_is_perfect_square(x) for x in result)


def _squares_by_theorem(n: int) -> int:
    """279 by number theory instead of DP. Lagrange: every n is a sum of four
    squares. Legendre: n needs all four exactly when n = 4^a(8b+7). Otherwise
    n needs one if it is a square, two if n - a² is a square for some a, and
    three if neither."""
    if _is_perfect_square(n):
        return 1
    if any(_is_perfect_square(n - a * a) for a in range(1, math.isqrt(n) + 1)):
        return 2
    while n % 4 == 0:
        n //= 4
    return 4 if n % 8 == 7 else 3


@pytest.mark.parametrize("n", list(range(1, 301)) + random.Random(279).sample(range(1, 10001), 3) + [9999, 10000])
def test_matches_theorem(n):
    want = _squares_by_theorem(n)
    assert Solution().numSquares(n) == want
    result = Solution.numSquaresWithList(n)
    assert len(result) == want
    assert sum(result) == n
    assert all(_is_perfect_square(x) for x in result)
