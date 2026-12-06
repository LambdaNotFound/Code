"""
Unit tests for tree_traversal.py — LeetCode 105, 145, 144, 94, 226 and 662
"""

import pytest

from dsa.binary_tree.build_tree_alt_test import BUILD_TREE_CASES
from dsa.binary_tree.tree_traversal import Solution
from dsa.types import TreeNode
from dsa.utils import build_tree, tree_to_vals


def right_chain(n: int, bottom: TreeNode | None = None) -> TreeNode | None:
    """1 → 2 → … → n, each the right child of the one before, then bottom."""
    root = bottom
    for val in range(n, 0, -1):
        root = TreeNode(val, None, root)
    return root


@pytest.mark.parametrize("preorder, inorder, want", BUILD_TREE_CASES)
def test_buildTree(preorder, inorder, want):
    # the cases of build_tree_alt_test.py, which carries Go's buildTreeCases
    assert tree_to_vals(Solution().buildTree(preorder, inorder)) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as TestPostorderTraversal in go/dsa/binary_tree/tree_traversal_test.go
    ([],                     []),
    ([1],                    [1]),
    ([1, None, 2, 3],        [3, 2, 1]),
    ([1, 2, 3, 4, 5, 6, 7],  [4, 5, 2, 6, 7, 3, 1]),

    ([1, 2, None, 3],        [3, 2, 1]),  # left-skewed
])
def test_postorderTraversal(vals, want):
    assert Solution().postorderTraversal(build_tree(vals)) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_preorderTraversal in go/dsa/binary_tree/tree_traversal_test.go
    ([],                     []),
    ([1],                    [1]),
    ([1, 2, 3],              [1, 2, 3]),
    ([1, 2, 3, 4, 5, 6, 7],  [1, 2, 4, 5, 3, 6, 7]),
    ([1, None, 2, None, 3],  [1, 2, 3]),

    ([1, None, 2, 3],        [1, 2, 3]),  # LeetCode example 1
])
def test_preorderTraversal(vals, want):
    assert Solution().preorderTraversal(build_tree(vals)) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_inorderTraversal in go/dsa/binary_tree/tree_traversal_test.go
    ([],                     []),
    ([1],                    [1]),
    ([2, 1, 3],              [1, 2, 3]),
    ([4, 2, 6, 1, 3, 5, 7],  [1, 2, 3, 4, 5, 6, 7]),

    ([1, None, 2, 3],        [1, 3, 2]),  # LeetCode example 1
])
def test_inorderTraversal(vals, want):
    assert Solution().inorderTraversal(build_tree(vals)) == want


def test_traversals_deep_tree():
    # LeetCode's largest tree for 94, 144 and 145 is 100 nodes; a chain of
    # 10,000 shows the stack versions need no recursion at all
    root = right_chain(10_000)
    want = list(range(1, 10_001))
    s = Solution()
    assert s.preorderTraversal(root) == want
    assert s.inorderTraversal(root) == want
    assert s.postorderTraversal(root) == want[::-1]


@pytest.mark.parametrize("method", ["invertTree", "invertTreeIterative"])
@pytest.mark.parametrize("vals, want", [
    # same cases as Test_invertTree in go/dsa/binary_tree/tree_traversal_test.go
    ([],                     []),
    ([1],                    [1]),
    ([2, 1, 3],              [2, 3, 1]),
    ([4, 2, 7, 1, 3, 6, 9],  [4, 7, 2, 9, 6, 3, 1]),
    ([1, 2, None, None, 3],  [1, None, 2, 3]),  # lopsided
])
def test_invertTree(method, vals, want):
    assert tree_to_vals(getattr(Solution(), method)(build_tree(vals))) == want


@pytest.mark.parametrize("root, want", [
    # same cases as Test_widthOfBinaryTree in go/dsa/binary_tree/tree_traversal_test.go
    (build_tree([1, 3, 2, 5, 3, None, 9]),                    4),
    (build_tree([1, 3, 2, 5]),                                2),
    (build_tree([1]),                                         1),
    (None,                                                    0),
    (build_tree([1, 2, 3]),                                   2),
    (build_tree([1, 3, 2, 5, None, None, 9, 6, None, 7]),     7),  # nulls inside a level count
    (right_chain(100, build_tree([0, 1, 2])),                 2),  # indices pass 2**64

    (right_chain(3_000),                                      1),
])
def test_widthOfBinaryTree(root, want):
    assert Solution().widthOfBinaryTree(root) == want
