"""
BST — Binary Search Tree

A BST is a binary tree satisfying the invariant:
  left.val < node.val < right.val   (strict; no duplicates)

Nodes are LeetCode's TreeNode. Where Go has a method, Python often has a
protocol, so the class works with the built-ins:

  Go                            Python
  NewBST() + Insert             BST(), BST([4, 2, 6])
  NewBSTFromSorted              BST.from_sorted(vals)
  NewBSTFromLevelOrder          BST.from_level_order(vals), None for no node
  Search(v) != nil              v in tree  (search(v) returns the node)
  Inorder()                     list(tree), or for val in tree
  Size(), IsEmpty()             len(tree), not tree
  SprintTree(), PrintTree()     str(tree), print(tree)

Every operation is a loop, including those Go writes recursively. CPython
allows about 1,000 nested calls by default, so a recursive insert would fail
on a tree built from 1,000 or so sorted values.

Complexity (h = height; O(log n) avg, O(n) worst on skewed trees):
  insert, delete, search, in      O(h) time, O(1) space
  min, max, floor, ceiling,
    predecessor, successor        O(h) time, O(1) space
  iteration                       O(n) time, O(h) space
  preorder, postorder             O(n) time, O(n) space for the result
  level_order, height             O(n) time, O(n) space
  len                             O(n) time, O(h) space

translated from go/dsa/bst/bst_core.go
"""

from collections import deque
from collections.abc import Iterable, Iterator, Sequence
from itertools import pairwise

from dsa.bst.bst import Solution
from dsa.types import TreeNode

# The tallest tree str() draws: 1023 cells wide.
MAX_PRINT_HEIGHT = 10


class BST:
    def __init__(self, vals: Iterable[int] = ()) -> None:
        self._root: TreeNode | None = None
        for val in vals:
            self.insert(val)

    @classmethod
    def from_sorted(cls, vals: Sequence[int]) -> "BST":
        """Build a height-balanced BST from sorted, distinct values."""
        tree = cls()
        tree._root = Solution().sortedArrayToBST(vals)
        return tree

    @classmethod
    def from_level_order(cls, vals: Iterable[int | None]) -> "BST":
        """
        Build a tree from LeetCode's level-order format; None means no node.

        This builds any binary tree, not only valid BSTs; check is_valid().
        """
        tree = cls()
        values = iter(vals)
        first = next(values, None)
        if first is None:
            return tree

        tree._root = TreeNode(first)
        queue = deque([tree._root])
        while queue:
            node = queue.popleft()
            # once values runs out, next() keeps returning None
            if (val := next(values, None)) is not None:
                node.left = TreeNode(val)
                queue.append(node.left)
            if (val := next(values, None)) is not None:
                node.right = TreeNode(val)
                queue.append(node.right)
        return tree

    @property
    def root(self) -> TreeNode | None:
        """The root node, for reading only; do not change the tree through it."""
        return self._root

    # --- insert and delete ---

    def insert(self, val: int) -> None:
        """Add val. A value already in the tree is ignored."""
        if self._root is None:
            self._root = TreeNode(val)
            return

        node = self._root
        while val != node.val:  # stops on val, whether it was there or just added
            if val < node.val:
                if node.left is None:
                    node.left = TreeNode(val)
                node = node.left
            else:
                if node.right is None:
                    node.right = TreeNode(val)
                node = node.right

    def delete(self, val: int) -> None:
        """
        Remove val, if it is in the tree.

        1. Leaf: remove it.
        2. One child: replace the node with that child.
        3. Two children: copy in the inorder successor's value, then remove
           the successor, which has no left child (case 1 or 2).

        Do not keep nodes across a delete. In case 3 the deleted value's node
        stays but takes the successor's value, and the successor's own node is
        removed from the tree.
        """
        parent, node = None, self._root
        while node and node.val != val:
            parent, node = node, node.left if val < node.val else node.right
        if node is None:
            return

        if node.left and node.right:
            target = node
            parent, node = node, node.right
            while node.left:
                parent, node = node, node.left
            target.val = node.val

        # node now has at most one child
        child = node.left or node.right
        if parent is None:
            self._root = child
        elif parent.left is node:
            parent.left = child
        else:
            parent.right = child

    # --- lookups: each returns a node, or None if there is none ---

    def search(self, target: int) -> TreeNode | None:
        node = self._root
        while node and node.val != target:
            node = node.left if target < node.val else node.right
        return node

    def __contains__(self, target: int) -> bool:
        return self.search(target) is not None

    def min(self) -> TreeNode | None:
        node = self._root
        while node and node.left:
            node = node.left
        return node

    def max(self) -> TreeNode | None:
        node = self._root
        while node and node.right:
            node = node.right
        return node

    # The next four share one walk: record each node that qualifies, then move
    # toward the target to look for a closer one.

    def floor(self, target: int) -> TreeNode | None:
        """The node with the largest value <= target."""
        node, res = self._root, None
        while node:
            if node.val <= target:
                res, node = node, node.right
            else:
                node = node.left
        return res

    def ceiling(self, target: int) -> TreeNode | None:
        """The node with the smallest value >= target."""
        node, res = self._root, None
        while node:
            if node.val >= target:
                res, node = node, node.left
            else:
                node = node.right
        return res

    def predecessor(self, target: int) -> TreeNode | None:
        """The node with the largest value < target."""
        node, res = self._root, None
        while node:
            if node.val < target:
                res, node = node, node.right
            else:
                node = node.left
        return res

    def successor(self, target: int) -> TreeNode | None:
        """The node with the smallest value > target."""
        node, res = self._root, None
        while node:
            if node.val > target:
                res, node = node, node.left
            else:
                node = node.right
        return res

    # --- traversals ---

    def __iter__(self) -> Iterator[int]:
        """Yield the values in ascending order (left, root, right), lazily."""
        stack: list[TreeNode] = []
        node = self._root
        while stack or node:
            if node:
                stack.append(node)
                node = node.left
            else:
                node = stack.pop()
                yield node.val
                node = node.right

    def preorder(self) -> list[int]:
        """Values in root, left, right order."""
        res: list[int] = []
        stack = [self._root]
        while stack:
            if node := stack.pop():
                res.append(node.val)
                stack += (node.right, node.left)  # left is popped first
        return res

    def postorder(self) -> list[int]:
        """Values in left, right, root order."""
        res: list[int] = []
        stack = [self._root]
        while stack:
            if node := stack.pop():
                res.append(node.val)  # root, right, left: postorder reversed
                stack += (node.left, node.right)
        res.reverse()
        return res

    def level_order(self) -> list[list[int]]:
        """Values grouped by level, left to right."""
        res: list[list[int]] = []
        level = [self._root] if self._root else []
        while level:
            res.append([node.val for node in level])
            level = [child for node in level for child in (node.left, node.right) if child]
        return res

    # --- size, height and validity ---

    def __len__(self) -> int:
        return sum(1 for _ in self)

    def __bool__(self) -> bool:
        """False when empty. Without this, truth testing would call the O(n) len()."""
        return self._root is not None

    def height(self) -> int:
        """The number of nodes on the longest root-to-leaf path; 0 when empty."""
        return len(self.level_order())

    def is_valid(self) -> bool:
        """Whether the values strictly increase in order, as a BST's must."""
        return all(a < b for a, b in pairwise(self))

    # --- printing ---

    def __str__(self) -> str:
        r"""
        Draw the tree top-down, the way LeetCode's illustrations do:

             4
            / \
           2   6
          / \ / \
          1 3 5 7

        Each row is a list of 2^h - 1 cells, all as wide as the longest value.
        A node with cell range [lo, hi] goes in the middle cell, mid, with '/'
        in cell mid-1 and '\' in cell mid+1 of the row below. Each node has its
        own column of cells, so values never overlap. The width doubles with
        each level, so trees taller than MAX_PRINT_HEIGHT are not drawn.

        There is no trailing newline, since print() adds one; Go's has one.
        """
        if self._root is None:
            return "<empty>"
        height = self.height()
        if height > MAX_PRINT_HEIGHT:
            return f"<tree too tall to print: height {height}, limit {MAX_PRINT_HEIGHT}>"

        width = max(len(str(val)) for val in self)
        cells = 2**height - 1
        rows = [[" " * width] * cells for _ in range(2 * height - 1)]

        def fill(node: TreeNode, depth: int, lo: int, hi: int) -> None:
            mid = (lo + hi) // 2
            rows[2 * depth][mid] = f"{node.val:^{width}}"
            if node.left:
                rows[2 * depth + 1][mid - 1] = "/".rjust(width)
                fill(node.left, depth + 1, lo, mid - 1)
            if node.right:
                rows[2 * depth + 1][mid + 1] = "\\".ljust(width)
                fill(node.right, depth + 1, mid + 1, hi)

        fill(self._root, 0, 0, cells - 1)
        return "\n".join("".join(row).rstrip() for row in rows)
