"""
Unit tests for build_tree_alt.py — LeetCode 105, by slicing

tree_traversal_test.py runs BUILD_TREE_CASES against the other 105 solution.
"""

import pytest

from dsa.binary_tree.build_tree_alt import Solution
from dsa.utils import tree_to_vals

BUILD_TREE_CASES = [
    # same cases as buildTreeCases in go/dsa/binary_tree/build_tree_alt_test.go
    ([3, 9, 20, 15, 7],     [9, 3, 15, 20, 7],     [3, 9, 20, None, None, 15, 7]),
    ([1],                   [1],                   [1]),
    ([1, 2, 3],             [3, 2, 1],             [1, 2, None, 3]),           # left-skewed
    ([1, 2, 3],             [1, 2, 3],             [1, None, 2, None, 3]),     # right-skewed
    ([1, 2, 4, 5, 3, 6, 7], [4, 2, 5, 1, 6, 3, 7], [1, 2, 3, 4, 5, 6, 7]),
    # a left subtree with a right child: each half is sized by the root's
    # position in inorder, not by its value
    ([1, 2, 3, 4],          [2, 4, 3, 1],          [1, 2, None, None, 3, 4]),
    ([-1, -2, -3],          [-2, -1, -3],          [-1, -2, -3]),

    ([],                    [],                    []),
]


@pytest.mark.parametrize("preorder, inorder, want", BUILD_TREE_CASES)
def test_buildTree(preorder, inorder, want):
    assert tree_to_vals(Solution().buildTree(preorder, inorder)) == want
