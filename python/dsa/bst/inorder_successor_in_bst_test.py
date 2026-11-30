"""
Unit tests for inorder_successor_in_bst.py — LeetCode 285: Inorder Successor in BST
"""

import pytest

from dsa.bst.inorder_successor_in_bst import Solution
from dsa.utils import build_tree, find_node


#        6
#      /   \
#     2     8
#    / \   / \
#   0   4 7   9
#      / \
#     3   5
@pytest.mark.parametrize("p, want", [
    # same cases as Test_inorderSuccessor in go/dsa/bst/bst_test.go
    (0, 2),     # leftmost node
    (2, 3),     # deep in the right subtree
    (5, 6),     # a distant ancestor
    (6, 7),     # root
    (8, 9),     # right child
    (9, None),  # the largest node has none
])
def test_inorderSuccessor(p, want):
    root = build_tree([6, 2, 8, 0, 4, 7, 9, None, None, 3, 5])
    got = Solution().inorderSuccessor(root, find_node(root, p))
    if want is None:
        assert got is None
    else:
        assert got is find_node(root, want)  # the node itself, not an equal one


def test_inorderSuccessor_single_node():
    root = build_tree([1])
    assert Solution().inorderSuccessor(root, root) is None
