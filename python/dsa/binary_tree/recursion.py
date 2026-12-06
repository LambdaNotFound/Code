"""
LeetCode binary tree problems solved by plain recursion

Every method recurses as deep as the tree is tall; see bst.py for CPython's
recursion limit.

translated from go/dsa/binary_tree/recursion.go
"""

from dsa.types import TreeNode


class Solution:
    """
    100. Same Tree

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/recursion.go
    """

    def isSameTree(self, p: TreeNode | None, q: TreeNode | None) -> bool:
        if p is None or q is None:
            return p is q  # both None
        return (
            p.val == q.val
            and self.isSameTree(p.left, q.left)
            and self.isSameTree(p.right, q.right)
        )

    """
    101. Symmetric Tree

    Compare the two subtrees as mirror images: outer children with each
    other, inner children with each other.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/recursion.go
    """

    def isSymmetric(self, root: TreeNode) -> bool:
        def mirrored(p: TreeNode | None, q: TreeNode | None) -> bool:
            if p is None or q is None:
                return p is q
            return p.val == q.val and mirrored(p.left, q.right) and mirrored(p.right, q.left)

        return mirrored(root.left, root.right)

    """
    110. Balanced Binary Tree

    The helper returns a subtree's height, or -1 once any subtree below is
    unbalanced, so one pass answers both questions.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/recursion.go
    """

    def isBalanced(self, root: TreeNode | None) -> bool:
        def height(node: TreeNode | None) -> int:
            if node is None:
                return 0
            left = height(node.left)
            if left == -1:
                return -1  # left subtree already unbalanced: stop early
            right = height(node.right)
            if right == -1:
                return -1
            if abs(left - right) > 1:
                return -1
            return max(left, right) + 1

        return height(root) != -1

    """
    572. Subtree of Another Tree

    Try isSameTree at every node of root.

    Time: O(m·n) Space: O(h)
    translated from go/dsa/binary_tree/recursion.go
    """

    def isSubtree(self, root: TreeNode | None, subRoot: TreeNode | None) -> bool:
        if root is None:
            return False
        if subRoot is None:
            return True
        return (
            self.isSameTree(root, subRoot)
            or self.isSubtree(root.left, subRoot)
            or self.isSubtree(root.right, subRoot)
        )

    """
    1145. Binary Tree Coloring Game

    Blue's best first move is a neighbor of x: its left child, right child or
    parent. Each one claims a whole region, since red can never cross into
    it: x's left subtree, x's right subtree, or everything outside x's
    subtree. Blue wins if one region holds more than half the nodes.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/binary_tree/recursion.go
    """

    def btreeGameWinningMove(self, root: TreeNode | None, n: int, x: int) -> bool:
        left_count = right_count = 0

        def count(node: TreeNode | None) -> int:
            nonlocal left_count, right_count
            if node is None:
                return 0
            left, right = count(node.left), count(node.right)
            if node.val == x:
                left_count, right_count = left, right
            return left + right + 1

        count(root)
        parent_count = n - 1 - left_count - right_count
        return max(left_count, right_count, parent_count) > n // 2
