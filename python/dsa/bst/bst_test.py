"""
Unit tests for bst.py — LeetCode 98, 108, 230, 235 and 450
"""

import pytest

from dsa.bst.bst import Solution
from dsa.utils import build_tree, find_node, tree_to_vals


def right_chain(n: int):
    """1 → 2 → … → n, each the right child of the one before."""
    vals: list = [1]
    for val in range(2, n + 1):
        vals += (None, val)
    return build_tree(vals)


INT32_MIN, INT32_MAX = -2**31, 2**31 - 1


@pytest.mark.parametrize("method", ["isValidBST", "isValidBSTInorder"])
@pytest.mark.parametrize("vals, want", [
    # same cases as TestIsValidBST in go/dsa/bst/bst_test.go
    ([],                                True),
    ([1],                               True),
    ([2, 1, 3],                         True),
    ([5, 6, 7],                         False),  # left child greater than root
    ([10, 5, 15, None, None, 6, 20],    False),  # 6 < 10, in the right subtree
    ([10, 5, 15, None, None, 12, 20],   True),
    ([1, None, 1],                      False),  # right child equals root
    ([1, 1],                            False),  # left child equals root
    ([10, 5, 15, None, 12],             False),  # 12 > 10, in the left subtree
    ([INT32_MAX],                       True),
    ([INT32_MIN],                       True),

    # 0 is falsy, so it must not be mistaken for "no previous value"
    ([0, None, -1],                     False),
    ([0, 0],                            False),
])
def test_isValidBST(method, vals, want):
    assert getattr(Solution(), method)(build_tree(vals)) is want


def test_isValidBSTInorder_deep_tree():
    # LeetCode's largest tree, as a chain: taller than CPython's default limit
    root = right_chain(10_000)
    assert Solution().isValidBSTInorder(root) is True


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_sortedArrayToBST in go/dsa/bst/bst_test.go, as exact
    # trees; each is height-balanced, with the upper middle value as its root
    ([0],                   [0]),
    ([-3, 0, 9],            [0, -3, 9]),
    ([-10, -3, 0, 5, 9],    [0, -3, 9, -10, None, 5]),
    ([1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]),

    ([],                    []),
    ([1, 3],                [3, 1]),
])
def test_sortedArrayToBST(nums, want):
    assert tree_to_vals(Solution().sortedArrayToBST(nums)) == want


@pytest.mark.parametrize("method", ["kthSmallest", "kthSmallestAlt"])
@pytest.mark.parametrize("vals, k, want", [
    # same cases as Test_kthSmallest in go/dsa/bst/bst_test.go
    ([6, 5, 10, 3, None, 8],             1, 3),
    ([3, 2, 5, 1, None, 4],              3, 3),
    ([2, 1, 3],                          3, 3),
    ([5],                                1, 5),

    # not balanced: the answer is the root, then inside a left subtree
    ([1, None, 4, 2, None, None, 3],     1, 1),
    ([1, None, 4, 2, None, None, 3],     3, 3),
])
def test_kthSmallest(method, vals, k, want):
    assert getattr(Solution(), method)(build_tree(vals), k) == want


#        6
#      /   \
#     2     8
#    / \   / \
#   0   4 7   9
#      / \
#     3   5
TREE = [6, 2, 8, 0, 4, 7, 9, None, None, 3, 5]


@pytest.mark.parametrize("method", ["lowestCommonAncestor", "lowestCommonAncestorIterative"])
@pytest.mark.parametrize("p, q, want", [
    # same cases as Test_lowestCommonAncestorBST in go/dsa/bst/bst_test.go
    (2, 8, 6),
    (2, 4, 2),
    (3, 5, 4),
    (7, 9, 8),
    (0, 5, 2),
    (8, 2, 6),  # p.val > q.val
    # one node is the other's ancestor, on each side and in each order
    (2, 0, 2),
    (0, 2, 2),
    (4, 2, 2),
])
def test_lowestCommonAncestor(method, p, q, want):
    root = build_tree(TREE)
    got = getattr(Solution(), method)(root, find_node(root, p), find_node(root, q))
    assert got is find_node(root, want)  # the node itself, not an equal one


@pytest.mark.parametrize("vals, key, want", [
    # same cases as Test_deleteNode in go/dsa/bst/bst_test.go, as exact trees
    ([5, 3, 7, 2, 4],        4, [5, 3, 7, 2]),           # leaf
    ([5, 3, 7, 2, 4],        3, [5, 4, 7, 2]),           # two children
    ([5, 3, 7, 2, 4],        6, [5, 3, 7, 2, 4]),        # not in the tree
    ([5, 3, 7, 2, 4],        5, [7, 3, None, 2, 4]),     # root
    ([],                     5, []),
    ([5, 3, None, 2],        3, [5, 2]),                 # one left child
    ([5, None, 7, None, 9],  7, [5, None, 9]),           # one right child
    ([5, 3, 8, None, None, 6], 5, [6, 3, 8]),            # successor is further left

    ([1],                    1, []),                     # the only node
    # the successor, 6, has a right child, which must be kept
    ([5, 3, 8, None, None, 6, None, None, 7], 5, [6, 3, 8, None, None, 7]),
])
def test_deleteNode(vals, key, want):
    assert tree_to_vals(Solution().deleteNode(build_tree(vals), key)) == want
