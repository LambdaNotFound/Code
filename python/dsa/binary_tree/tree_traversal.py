"""
LeetCode binary tree problems: traversals and tree building

The three traversals and 662 use an explicit stack or queue, so they work on
a tree of any height. buildTree and invertTree recurse; see bst.py for
CPython's recursion limit.

translated from go/dsa/binary_tree/tree_traversal.go
"""

from collections import deque

from dsa.types import TreeNode


class Solution:
    """
    105. Construct Binary Tree from Preorder and Inorder Traversal

    preorder[0] is the root. Its position in inorder gives the size of the
    left subtree, which splits both lists. Go recurses on subslices, which
    share the array; Python slices copy, so this passes index bounds instead.
    build_tree_alt.py keeps the slicing version.

    Time: O(n²) worst case, for a skewed tree: each call scans inorder for
    its root. O(n log n) for a balanced tree.
    Space: O(n) call stack worst case
    translated from go/dsa/binary_tree/tree_traversal.go
    """

    def buildTree(self, preorder: list[int], inorder: list[int]) -> TreeNode | None:
        # build(pre, lo, hi): the tree whose preorder starts at preorder[pre]
        # and whose inorder is inorder[lo:hi]
        def build(pre: int, lo: int, hi: int) -> TreeNode | None:
            if lo == hi:
                return None
            root_val = preorder[pre]
            idx = inorder.index(root_val, lo, hi)
            left_size = idx - lo
            return TreeNode(
                root_val,
                build(pre + 1, lo, idx),
                build(pre + 1 + left_size, idx + 1, hi),
            )

        return build(0, 0, len(inorder))

    """
    145. Binary Tree Postorder Traversal

    Visit root, right, left (a mirrored preorder), then reverse the result
    into left, right, root.

    Time: O(n) Space: O(h) stack
    translated from go/dsa/binary_tree/tree_traversal.go
    """

    def postorderTraversal(self, root: TreeNode | None) -> list[int]:
        res: list[int] = []
        stack: list[TreeNode] = []
        node = root
        while node or stack:
            if node:
                res.append(node.val)  # root, right, left
                stack.append(node)
                node = node.right
            else:
                node = stack.pop().left
        res.reverse()  # left, right, root
        return res

    """
    144. Binary Tree Preorder Traversal

    Time: O(n) Space: O(h) stack
    translated from go/dsa/binary_tree/tree_traversal.go
    """

    def preorderTraversal(self, root: TreeNode | None) -> list[int]:
        res: list[int] = []
        stack: list[TreeNode] = []
        node = root
        while node or stack:
            if node:
                res.append(node.val)  # visit root, then walk left
                stack.append(node)
                node = node.left
            else:
                node = stack.pop().right  # left subtree done: go right
        return res

    """
    94. Binary Tree Inorder Traversal

    Time: O(n) Space: O(h) stack
    translated from go/dsa/binary_tree/tree_traversal.go
    """

    def inorderTraversal(self, root: TreeNode | None) -> list[int]:
        res: list[int] = []
        stack: list[TreeNode] = []
        node = root
        while node or stack:
            if node:
                stack.append(node)  # walk left first
                node = node.left
            else:
                node = stack.pop()
                res.append(node.val)  # left subtree done: visit, then go right
                node = node.right
        return res

    """
    226. Invert Binary Tree

    Both versions swap every node's children.

    Time: O(n) Space: O(h), the call stack or the explicit one
    translated from go/dsa/binary_tree/tree_traversal.go
    """

    def invertTree(self, root: TreeNode | None) -> TreeNode | None:
        if root:
            root.left, root.right = self.invertTree(root.right), self.invertTree(root.left)
        return root

    def invertTreeIterative(self, root: TreeNode | None) -> TreeNode | None:
        stack = [root] if root else []  # a stack, so DFS order; any order works
        while stack:
            node = stack.pop()
            node.left, node.right = node.right, node.left
            stack.extend(child for child in (node.left, node.right) if child)
        return root

    """
    662. Maximum Width of Binary Tree

    Heap indices: a node at idx has children 2*idx+1 and 2*idx+2, and a
    level's width is its last index minus its first, plus one. Go's ints
    wrap on a tree deeper than 63 levels; Python's never overflow, so the
    indices just grow, to about 3,000 bits on LeetCode's deepest tree.

    Time: O(n) Space: O(w), the widest level
    translated from go/dsa/binary_tree/tree_traversal.go
    """

    def widthOfBinaryTree(self, root: TreeNode | None) -> int:
        if root is None:
            return 0

        queue = deque([(root, 0)])
        res = 0
        while queue:
            res = max(res, queue[-1][1] - queue[0][1] + 1)
            for _ in range(len(queue)):
                node, idx = queue.popleft()
                if node.left:
                    queue.append((node.left, idx * 2 + 1))
                if node.right:
                    queue.append((node.right, idx * 2 + 2))
        return res
