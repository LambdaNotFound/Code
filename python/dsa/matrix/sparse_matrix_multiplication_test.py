"""
Unit tests for sparse_matrix_multiplication.py — LeetCode 311
"""

import random

import pytest

from dsa.matrix.sparse_matrix_multiplication import Solution

METHODS = ["multiply", "multiplyCompressed"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("mat1, mat2, want", [
    # same cases as Test_multiplyMatrix in go/dsa/matrix/sparse_matrix_test.go
    ([[1, 0, 0], [-1, 0, 3]], [[7, 0, 0], [0, 0, 0], [0, 0, 1]], [[7, 0, 0], [-7, 0, 3]]),
    ([[1, 0], [0, 1]], [[1, 0], [0, 1]], [[1, 0], [0, 1]]),
    ([[0, 0], [0, 0]], [[1, 2], [3, 4]], [[0, 0], [0, 0]]),
    ([[3]], [[4]], [[12]]),
    ([[1, 2]], [[3], [4]], [[11]]),
    ([[1, 1], [1, 1]], [[1, 1], [1, 1]], [[2, 2], [2, 2]]),
])
def test_multiply(method, mat1, mat2, want):
    assert getattr(Solution(), method)(mat1, mat2) == want


def product_by_definition(mat1, mat2):
    """The plain triple loop, with no zero skipping."""
    return [[sum(a * b for a, b in zip(row, col)) for col in zip(*mat2)] for row in mat1]


@pytest.mark.parametrize("method", METHODS)
def test_multiply_matches_definition(method):
    rng = random.Random(311)

    def random_sparse(rows, cols, nonzero_one_in):
        return [[rng.randint(-100, 100) if rng.randrange(nonzero_one_in) == 0 else 0 for _ in range(cols)]
                for _ in range(rows)]

    cases = []
    for _ in range(500):
        m, k, n = rng.randint(1, 5), rng.randint(1, 5), rng.randint(1, 5)
        cases.append((random_sparse(m, k, rng.randint(1, 3)), random_sparse(k, n, rng.randint(1, 3))))
    # LeetCode's limits: 100 × 100 times 100 × 100, mostly zeros
    cases.append((random_sparse(100, 100, 20), random_sparse(100, 100, 20)))
    for mat1, mat2 in cases:
        assert getattr(Solution(), method)(mat1, mat2) == product_by_definition(mat1, mat2), (mat1, mat2)
