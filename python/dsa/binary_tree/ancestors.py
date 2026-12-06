"""
LeetCode binary tree problems: ancestors

Both methods recurse as deep as the tree is tall, and CPython allows about
1,000 nested calls by default, so a taller tree raises RecursionError unless
the limit is raised.

translated from go/dsa/binary_tree/ancestors.go
"""

from dsa.types import TreeNode


class Solution:
    """
    236. Lowest Common Ancestor of a Binary Tree

    Each subtree returns p or q if it holds one of them, and None if it holds
    neither. The first node that hears back from both sides is the answer.
    When only one side answers, that answer passes up, which also covers p
    being an ancestor of q.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/ancestors.go
    """

    def lowestCommonAncestor(self, root: TreeNode | None, p: TreeNode, q: TreeNode) -> TreeNode | None:
        if root is None or root is p or root is q:
            return root

        left = self.lowestCommonAncestor(root.left, p, q)
        right = self.lowestCommonAncestor(root.right, p, q)
        if left and right:  # p and q on different sides
            return root
        return left or right

    """
    1026. Maximum Difference Between Node and Ancestor

    Carry the smallest and largest values on the path down from the root.
    A node's largest difference with any ancestor is against one of the two.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/ancestors.go
    """

    def maxAncestorDiff(self, root: TreeNode | None) -> int:
        if root is None:
            return 0
        res = 0

        def dfs(node: TreeNode | None, lo: int, hi: int) -> None:
            nonlocal res
            if node is None:
                return
            res = max(res, node.val - lo, hi - node.val)
            lo, hi = min(lo, node.val), max(hi, node.val)
            dfs(node.left, lo, hi)
            dfs(node.right, lo, hi)

        dfs(root, root.val, root.val)
        return res
