"""
LeetCode BST problems

The recursive methods go as deep as the tree is tall, and CPython allows about
1,000 nested calls by default, so a taller tree raises RecursionError unless
the limit is raised. The iterative methods have no such limit.

translated from go/dsa/bst/bst.go
"""

import math

from dsa.types import TreeNode


class Solution:
    """
    98. Validate Binary Search Tree

    lower < node.val < upper, with the bounds inherited from all ancestors.
    Infinite bounds lie outside every int, so no value collides with them.

    Time: O(n) Space: O(h) call stack
    translated from go/dsa/bst/bst.go
    """

    def isValidBST(self, root: TreeNode | None) -> bool:
        def validate(node: TreeNode | None, lower: float, upper: float) -> bool:
            if node is None:
                return True
            return (
                lower < node.val < upper
                and validate(node.left, lower, node.val)
                and validate(node.right, node.val, upper)
            )

        return validate(root, -math.inf, math.inf)

    # Iterative in-order traversal: a BST's values come out strictly increasing.
    # prev is None until the first visit, so that visit needs no sentinel.
    def isValidBSTInorder(self, root: TreeNode | None) -> bool:
        stack: list[TreeNode] = []
        node, prev = root, None
        while stack or node:
            if node:
                stack.append(node)
                node = node.left
            else:
                node = stack.pop()
                if prev is not None and node.val <= prev:  # prev can be 0
                    return False
                prev = node.val
                node = node.right
        return True

    """
    108. Convert Sorted Array to Binary Search Tree

    Pass index bounds [lo, hi) instead of slices: a Python slice copies, which
    would make this O(n log n). A Go slice does not.

    Time: O(n) Space: O(log n) call stack
    translated from go/dsa/bst/bst.go
    """

    def sortedArrayToBST(self, nums: list[int]) -> TreeNode | None:
        def build(lo: int, hi: int) -> TreeNode | None:
            if lo == hi:
                return None
            mid = (lo + hi) // 2
            return TreeNode(nums[mid], build(lo, mid), build(mid + 1, hi))

        return build(0, len(nums))

    """
    230. Kth Smallest Element in a BST

    Iterative in-order traversal that stops at the kth value.

    Time: O(h + k) Space: O(h)
    translated from go/dsa/bst/bst.go
    """

    def kthSmallest(self, root: TreeNode | None, k: int) -> int:
        stack: list[TreeNode] = []
        node = root
        while stack or node:
            if node:
                stack.append(node)
                node = node.left
            else:
                node = stack.pop()
                k -= 1
                if k == 0:
                    return node.val
                node = node.right
        return -1

    # Collects every value in order, then indexes: O(n) time and space.
    def kthSmallestAlt(self, root: TreeNode | None, k: int) -> int:
        stack: list[TreeNode] = []
        values: list[int] = []
        node = root
        while stack or node:
            if node:
                stack.append(node)
                node = node.left
            else:
                node = stack.pop()
                values.append(node.val)
                node = node.right
        return values[k - 1]

    """
    235. Lowest Common Ancestor of a Binary Search Tree

    The first node that does not have both p and q on the same side.

    Time: O(h) Space: O(h) call stack
    translated from go/dsa/bst/bst.go (lowestCommonAncestorBST)
    """

    def lowestCommonAncestor(self, root: TreeNode, p: TreeNode, q: TreeNode) -> TreeNode:
        if p.val < root.val and q.val < root.val:
            return self.lowestCommonAncestor(root.left, p, q)
        if p.val > root.val and q.val > root.val:
            return self.lowestCommonAncestor(root.right, p, q)
        return root

    # The same walk as a loop, in O(1) space. Ordering the two values first
    # lets one chained comparison test whether root lies between them.
    def lowestCommonAncestorIterative(
        self, root: TreeNode | None, p: TreeNode, q: TreeNode
    ) -> TreeNode | None:
        lo, hi = sorted((p.val, q.val))
        while root:
            if lo <= root.val <= hi:  # inclusive: root can be p or q itself
                return root
            root = root.left if hi < root.val else root.right
        return None

    """
    450. Delete Node in a BST

    Time: O(h) Space: O(h) call stack
    translated from go/dsa/bst/bst.go
    """

    def deleteNode(self, root: TreeNode | None, key: int) -> TreeNode | None:
        if root is None:
            return None
        if key < root.val:
            root.left = self.deleteNode(root.left, key)
        elif key > root.val:
            root.right = self.deleteNode(root.right, key)
        else:
            if root.left is None:
                return root.right
            if root.right is None:
                return root.left
            # copy the in-order successor's value here, then delete it from
            # the right subtree
            succ = root.right
            while succ.left:
                succ = succ.left
            root.val = succ.val
            root.right = self.deleteNode(root.right, succ.val)
        return root
