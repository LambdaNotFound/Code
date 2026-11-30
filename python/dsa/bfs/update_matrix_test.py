"""
Unit tests for update_matrix.py — LeetCode 542: 01 Matrix
"""

import pytest

from dsa.bfs.update_matrix import Solution


@pytest.mark.parametrize("mat, want", [
    # same cases as Test_updateMatrix in go/dsa/bfs/update_matrix_test.go
    ([[0, 0, 0], [0, 1, 0], [1, 1, 1]], [[0, 0, 0], [0, 1, 0], [1, 2, 1]]),
    ([[0, 0], [0, 0]],                  [[0, 0], [0, 0]]),
    ([[0, 1, 1], [1, 1, 1], [1, 1, 1]], [[0, 1, 2], [1, 2, 3], [2, 3, 4]]),
    ([[0]],                             [[0]]),
    ([[0, 0, 1, 1], [1, 1, 1, 0]],      [[0, 0, 1, 1], [1, 1, 1, 0]]),
    ([[0, 1, 0], [1, 1, 1], [0, 1, 0]], [[0, 1, 0], [1, 2, 1], [0, 1, 0]]),

    # the only zero is last, so the search goes up and left
    ([[1, 1], [1, 0]],                  [[2, 1], [1, 0]]),
])
def test_updateMatrix(mat, want):
    original = [row[:] for row in mat]
    assert Solution().updateMatrix(mat) == want
    assert mat == original  # the input is left as it was
