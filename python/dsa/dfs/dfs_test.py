"""
Unit tests for dfs.py — LeetCode 733
"""

import pytest

from dsa.dfs.dfs import Solution


@pytest.mark.parametrize("image, sr, sc, color, want", [
    # same cases as Test_floodFill in go/dsa/dfs/dfs_test.go
    ([[1, 1, 1], [1, 1, 0], [1, 0, 1]], 1, 1, 2, [[2, 2, 2], [2, 2, 0], [2, 0, 1]]),  # LeetCode 1
    ([[0, 0, 0], [0, 0, 0]], 0, 0, 0, [[0, 0, 0], [0, 0, 0]]),                        # LeetCode 2
    ([[0, 0, 0], [0, 1, 1]], 1, 1, 1, [[0, 0, 0], [0, 1, 1]]),
    ([[0]], 0, 0, 2, [[2]]),
    ([[1, 0, 1], [0, 1, 0], [1, 0, 1]], 0, 0, 3, [[3, 0, 1], [0, 1, 0], [1, 0, 1]]),  # diagonals stay
    ([[1, 1, 1], [1, 0, 1], [1, 1, 1]], 2, 2, 5, [[5, 5, 5], [5, 0, 5], [5, 5, 5]]),

    ([[0, 1], [1, 0]], 0, 1, 1, [[0, 1], [1, 0]]),  # new color equals the old one elsewhere too
])
def test_floodFill(image, sr, sc, color, want):
    assert Solution().floodFill(image, sr, sc, color) == want


def test_floodFill_largest_region():
    # 50 × 50 of one color: 2,500 cells, deeper than the default recursion limit
    image = [[7] * 50 for _ in range(50)]
    assert Solution().floodFill(image, 25, 25, 1) == [[1] * 50 for _ in range(50)]
