"""
LeetCode binary tree problems: depth-first

Both methods recurse as deep as the tree is tall; see bst.py for CPython's
recursion limit.

translated from go/dsa/binary_tree/tree_dfs.go
"""

from dsa.types import TreeNode


class Solution:
    """
    543. Diameter of Binary Tree

    depth(node) counts the nodes on the longest path down from node. The
    longest path through a node joins the longest paths down from its two
    children, so it has depth(left) + depth(right) edges.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/tree_dfs.go
    """

    def diameterOfBinaryTree(self, root: TreeNode | None) -> int:
        res = 0

        def depth(node: TreeNode | None) -> int:
            nonlocal res
            if node is None:
                return 0
            left, right = depth(node.left), depth(node.right)
            res = max(res, left + right)  # edges through node
            return 1 + max(left, right)  # nodes on the longest path down

        depth(root)
        return res

    """
    104. Maximum Depth of Binary Tree

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/tree_dfs.go
    """

    def maxDepth(self, root: TreeNode | None) -> int:
        if root is None:
            return 0
        return 1 + max(self.maxDepth(root.left), self.maxDepth(root.right))
