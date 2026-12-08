"""
Unit tests for matrix.py — LeetCode 54, 73, 48
"""

import copy
import random

import pytest

from dsa.matrix.matrix import Solution

SET_ZEROES_METHODS = ["setZeroes", "setZeroesMarkers"]


@pytest.mark.parametrize("method", SET_ZEROES_METHODS)
@pytest.mark.parametrize("matrix, want", [
    # same cases as Test_setZeroes in go/dsa/matrix/matrix_test.go
    ([[1, 1, 1], [1, 0, 1], [1, 1, 1]], [[1, 0, 1], [0, 0, 0], [1, 0, 1]]),
    ([[0, 1, 2, 0], [3, 4, 5, 2], [1, 3, 1, 5]], [[0, 0, 0, 0], [0, 4, 5, 0], [0, 3, 1, 0]]),
    ([[1, 2], [3, 4]], [[1, 2], [3, 4]]),
    ([[0, 0], [0, 0]], [[0, 0], [0, 0]]),
    ([[0]], [[0]]),
    ([[0, 1, 1], [1, 1, 1], [1, 1, 1]], [[0, 0, 0], [0, 1, 1], [0, 1, 1]]),
])
def test_set_zeroes(method, matrix, want):
    matrix = copy.deepcopy(matrix)
    assert getattr(Solution(), method)(matrix) is None
    assert matrix == want


def zeroed_copy(matrix):
    """73's answer from the untouched input: 0 where the row or column holds a 0."""
    zero_rows = {i for i, row in enumerate(matrix) if 0 in row}
    zero_cols = {j for j, col in enumerate(zip(*matrix)) if 0 in col}
    return [[0 if i in zero_rows or j in zero_cols else value for j, value in enumerate(row)]
            for i, row in enumerate(matrix)]


@pytest.mark.parametrize("method", SET_ZEROES_METHODS)
def test_set_zeroes_matches_definition(method):
    rng = random.Random(73)

    def random_matrix(m, n, zero_one_in):
        return [[0 if rng.randrange(zero_one_in) == 0 else rng.randint(1, 9) for _ in range(n)]
                for _ in range(m)]

    cases = [random_matrix(rng.randint(1, 6), rng.randint(1, 6), rng.randint(2, 7)) for _ in range(500)]
    cases.append(random_matrix(200, 200, 5000))  # LeetCode's largest, a handful of zeros
    for matrix in cases:
        got = copy.deepcopy(matrix)
        getattr(Solution(), method)(got)
        assert got == zeroed_copy(matrix), matrix


@pytest.mark.parametrize("matrix, want", [
    # same cases as Test_spiralOrder in go/dsa/matrix/matrix_test.go
    ([[1, 2, 3], [4, 5, 6], [7, 8, 9]], [1, 2, 3, 6, 9, 8, 7, 4, 5]),
    ([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]], [1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]),
    ([[7]], [7]),
    ([[1, 2, 3]], [1, 2, 3]),
    ([[1], [2], [3]], [1, 2, 3]),
    ([[1, 2], [3, 4], [5, 6]], [1, 2, 4, 6, 5, 3]),
])
def test_spiral_order(matrix, want):
    assert Solution().spiralOrder(matrix) == want


def spiral_by_steps(matrix):
    """Walk the spiral one cell at a time, turning clockwise at an edge or a visited cell."""
    m, n = len(matrix), len(matrix[0])
    seen = set()
    steps = [(0, 1), (1, 0), (0, -1), (-1, 0)]
    out, r, c, d = [], 0, 0, 0
    while len(out) < m * n:
        out.append(matrix[r][c])
        seen.add((r, c))
        nr, nc = r + steps[d][0], c + steps[d][1]
        if not (0 <= nr < m and 0 <= nc < n) or (nr, nc) in seen:
            d = (d + 1) % 4
            nr, nc = r + steps[d][0], c + steps[d][1]
        r, c = nr, nc
    return out


def distinct_matrix(m, n):
    """Cells numbered 0, 1, 2, … in row-major order, so a misplaced or repeated read shows."""
    return [[i * n + j for j in range(n)] for i in range(m)]


def test_spiral_order_matches_steps():
    for m in range(1, 11):  # every shape up to LeetCode's 10 × 10
        for n in range(1, 11):
            matrix = distinct_matrix(m, n)
            assert Solution().spiralOrder(matrix) == spiral_by_steps(matrix), (m, n)


@pytest.mark.parametrize("matrix, want", [
    # same cases as Test_rotateImage in go/dsa/matrix/matrix_test.go
    ([[1]], [[1]]),
    ([[1, 2], [3, 4]], [[3, 1], [4, 2]]),
    ([[1, 2, 3], [4, 5, 6], [7, 8, 9]], [[7, 4, 1], [8, 5, 2], [9, 6, 3]]),
    ([[5, 1, 9, 11], [2, 4, 8, 10], [13, 3, 6, 7], [15, 14, 12, 16]],
     [[15, 13, 2, 5], [14, 3, 4, 1], [12, 6, 8, 9], [16, 7, 10, 11]]),
    ([[1, 0, 0], [0, 1, 0], [0, 0, 1]], [[0, 0, 1], [0, 1, 0], [1, 0, 0]]),
])
def test_rotate(matrix, want):
    matrix = copy.deepcopy(matrix)
    rows = list(matrix)
    assert Solution().rotate(matrix) is None
    assert matrix == want
    assert sorted(map(id, matrix)) == sorted(map(id, rows)), "rotate replaced the row lists"


def test_rotate_matches_formula():
    for n in range(1, 21):  # LeetCode's limit
        matrix = distinct_matrix(n, n)
        want = distinct_matrix(n, n)
        for i in range(n):
            for j in range(n):
                want[j][n - 1 - i] = matrix[i][j]  # clockwise: row i becomes column n-1-i
        Solution().rotate(matrix)
        assert matrix == want, n
