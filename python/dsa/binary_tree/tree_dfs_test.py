"""
Unit tests for tree_dfs.py — LeetCode 543 and 104
"""

import pytest

from dsa.binary_tree.tree_dfs import Solution
from dsa.utils import build_tree


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_diameterOfBinaryTree in go/dsa/binary_tree/tree_dfs_test.go
    ([],                             0),
    ([1],                            0),
    ([1, 2, 3, 4, 5],                3),  # 4 → 2 → 1 → 3
    ([1, None, 2, None, 3, None, 4], 3),
    ([1, 2, None, 3, 4, 5, None, None, 6], 4),  # 5 → 3 → 2 → 4 → 6, below the root

    ([1, 2],                         1),
])
def test_diameterOfBinaryTree(vals, want):
    assert Solution().diameterOfBinaryTree(build_tree(vals)) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_maxDepth in go/dsa/binary_tree/tree_dfs_test.go
    ([],                             0),
    ([1],                            1),
    ([1, 2, 3, 4, 5],                3),
    ([1, None, 2, None, 3, None, 4], 4),

    ([3, 9, 20, None, None, 15, 7],  3),
])
def test_maxDepth(vals, want):
    assert Solution().maxDepth(build_tree(vals)) == want
