"""
Unit tests for ancestors.py — LeetCode 236 and 1026
"""

import pytest

from dsa.binary_tree.ancestors import Solution
from dsa.utils import build_tree, find_node

BST = [6, 2, 8, 0, 4, 7, 9, None, None, 3, 5]
PLAIN = [3, 5, 1, 6, 2, 0, 8, None, None, 7, 4]  # LeetCode's example: not a BST


@pytest.mark.parametrize("vals, p, q, want", [
    # same cases as Test_lowestCommonAncestor in go/dsa/binary_tree/ancestors_test.go
    (BST,   2, 8, 6),
    (BST,   2, 4, 2),
    (BST,   3, 5, 4),
    (BST,   0, 5, 2),
    (BST,   7, 9, 8),
    (PLAIN, 5, 1, 3),
    (PLAIN, 5, 4, 5),  # p is an ancestor of q
    (PLAIN, 7, 8, 3),
    (PLAIN, 6, 4, 5),
    (PLAIN, 0, 1, 1),

    (PLAIN, 4, 5, 5),  # q is an ancestor of p
    ([1, 2], 2, 1, 1),
])
def test_lowestCommonAncestor(vals, p, q, want):
    root = build_tree(vals)
    got = Solution().lowestCommonAncestor(root, find_node(root, p), find_node(root, q))
    assert got is find_node(root, want)


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_maxAncestorDiff in go/dsa/binary_tree/ancestors_test.go
    ([],                                              0),
    ([5],                                             0),
    ([8, 3, None, 1],                                 7),
    ([8, 3, 10, 1, 6, None, 14, None, None, 4, 7, 13], 7),
    ([1, None, 2, None, 3],                           2),
    ([1, None, 2, None, 0, 3],                        3),  # the minimum sits above the maximum

    ([0, 100000, None, 0],                            100000),  # LeetCode's value limit
])
def test_maxAncestorDiff(vals, want):
    assert Solution().maxAncestorDiff(build_tree(vals)) == want
