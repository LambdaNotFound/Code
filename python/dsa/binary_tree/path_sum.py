"""
LeetCode binary tree problems: path sums

Both methods recurse as deep as the tree is tall; see bst.py for CPython's
recursion limit.

translated from go/dsa/binary_tree/path_sum.go
"""

from dsa.types import TreeNode


class Solution:
    """
    124. Binary Tree Maximum Path Sum

    Postorder: each node learns the best downward path from each child, and
    drops one that sums below zero. The best path through the node uses both
    children; the path it reports to its parent can use only one.

    The path does not need to pass through the root.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/path_sum.go
    """

    def maxPathSum(self, root: TreeNode) -> int:
        best = root.val  # the root alone is a path, so a lower bound

        def dfs(node: TreeNode | None) -> int:
            nonlocal best
            if node is None:
                return 0
            left = max(dfs(node.left), 0)  # exclude a negative sum
            right = max(dfs(node.right), 0)
            best = max(best, node.val + left + right)
            return node.val + max(left, right)

        dfs(root)
        return best

    """
    113. Path Sum II

    Every root-to-leaf path whose values sum to targetSum. Backtracking keeps
    one path list, and copies it only when a leaf matches.

    Time: O(n²) worst case, copying long paths Space: O(h) besides the output
    translated from go/dsa/binary_tree/path_sum.go
    """

    def pathSum(self, root: TreeNode | None, targetSum: int) -> list[list[int]]:
        res: list[list[int]] = []
        path: list[int] = []

        def backtrack(node: TreeNode | None, remaining: int) -> None:
            if node is None:
                return
            path.append(node.val)
            remaining -= node.val
            if node.left is None and node.right is None and remaining == 0:
                res.append(path.copy())
            else:
                backtrack(node.left, remaining)
                backtrack(node.right, remaining)
            path.pop()

        backtrack(root, targetSum)
        return res
