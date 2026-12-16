"""Binary tree: bottom-up recursion with a global answer, top-down recursion
with state passed down, level order, an iterative in-order generator, lowest
common ancestor, and building a tree from two traversals.

Lines marked SLOT change from problem to problem. Recursion here is as deep
as the tree: a skewed tree of 10^4 nodes passes Python's ~1000-frame limit,
so switch to the iterative shapes (level_order, inorder) or an explicit stack.
"""

from collections import deque
from collections.abc import Iterator


class TreeNode:
    """LeetCode's binary tree node."""

    def __init__(self, val: int = 0, left: "TreeNode | None" = None, right: "TreeNode | None" = None):
        self.val = val
        self.left = left
        self.right = right


def from_level_order(vals: list[int | None]) -> TreeNode | None:
    """Build a tree from LeetCode's level-order list (test helper)."""
    if not vals or vals[0] is None:
        return None
    root = TreeNode(vals[0])
    queue = deque([root])
    i = 1
    while queue and i < len(vals):
        node = queue.popleft()
        if vals[i] is not None:
            node.left = TreeNode(vals[i])
            queue.append(node.left)
        if i + 1 < len(vals) and vals[i + 1] is not None:
            node.right = TreeNode(vals[i + 1])
            queue.append(node.right)
        i += 2
    return root


def max_path_sum(root: TreeNode | None) -> int:
    """Largest sum over any path between two nodes. 124, 543, 110.

    Bottom-up: return what a parent can extend (one branch), and update the
    global best with the path that bends through the node.

    >>> max_path_sum(from_level_order([-10, 9, 20, None, None, 15, 7]))
    42
    """
    best = float("-inf")

    def gain(node: TreeNode | None) -> int:
        nonlocal best
        if node is None:
            return 0
        left, right = max(gain(node.left), 0), max(gain(node.right), 0)  # SLOT: combine children
        best = max(best, node.val + left + right)  # SLOT: an answer that bends through node
        return node.val + max(left, right)  # SLOT: what the parent can extend

    gain(root)
    return int(best)


def path_sum(root: TreeNode | None, target: int) -> list[list[int]]:
    """Every root-to-leaf path summing to target. 113, 112, 257, 1026.

    Top-down: state flows down as arguments; the path is backtracked.

    >>> path_sum(from_level_order([5, 4, 8, 11, None, 13, 4, 7, 2, None, None, 5, 1]), 22)
    [[5, 4, 11, 2], [5, 8, 4, 5]]
    """
    res: list[list[int]] = []
    path: list[int] = []

    def dfs(node: TreeNode | None, remain: int) -> None:
        if node is None:
            return
        path.append(node.val)
        remain -= node.val
        if node.left is None and node.right is None and remain == 0:  # SLOT: leaf check
            res.append(path[:])
        dfs(node.left, remain)
        dfs(node.right, remain)
        path.pop()

    dfs(root, target)
    return res


def level_order(root: TreeNode | None) -> list[list[int]]:
    """Values level by level. 102, 103, 199, 958.

    >>> level_order(from_level_order([3, 9, 20, None, None, 15, 7]))
    [[3], [9, 20], [15, 7]]
    """
    res: list[list[int]] = []
    queue = deque([root] if root else [])
    while queue:
        level = []
        for _ in range(len(queue)):  # exactly one level
            node = queue.popleft()
            level.append(node.val)  # SLOT: per-node work
            if node.left:
                queue.append(node.left)
            if node.right:
                queue.append(node.right)
        res.append(level)  # SLOT: per-level work
    return res


def inorder(root: TreeNode | None) -> Iterator[int]:
    """Yield values in order with an explicit stack. 94, 173, 230, 98.

    A generator stops early for free: islice gives the kth smallest (230).

    >>> from itertools import islice
    >>> root = from_level_order([5, 3, 6, 2, 4, None, None, 1])
    >>> list(inorder(root)), next(islice(inorder(root), 2, None))
    ([1, 2, 3, 4, 5, 6], 3)
    """
    stack: list[TreeNode] = []
    node = root
    while node or stack:
        while node:
            stack.append(node)
            node = node.left
        node = stack.pop()
        yield node.val  # SLOT: visit
        node = node.right


def lowest_common_ancestor(root: TreeNode | None, p: TreeNode, q: TreeNode) -> TreeNode | None:
    """Deepest node with both p and q in its subtree; both must exist. 236, 1644.

    >>> root = from_level_order([3, 5, 1, 6, 2, 0, 8, None, None, 7, 4])
    >>> five, one, four = root.left, root.right, root.left.right.right
    >>> lowest_common_ancestor(root, five, one).val, lowest_common_ancestor(root, five, four).val
    (3, 5)
    """
    if root is None or root is p or root is q:
        return root
    left = lowest_common_ancestor(root.left, p, q)
    right = lowest_common_ancestor(root.right, p, q)
    if left and right:
        return root
    return left or right


def build_tree(preorder: list[int], inorder_vals: list[int]) -> TreeNode | None:
    """Rebuild a tree of unique values from preorder and inorder. 105, 106.

    >>> level_order(build_tree([3, 9, 20, 15, 7], [9, 3, 15, 20, 7]))
    [[3], [9, 20], [15, 7]]
    """
    pos = {v: i for i, v in enumerate(inorder_vals)}
    pre = iter(preorder)

    def build(lo: int, hi: int) -> TreeNode | None:  # builds inorder_vals[lo:hi]
        if lo == hi:
            return None
        root = TreeNode(next(pre))
        mid = pos[root.val]
        root.left = build(lo, mid)  # left first: preorder lists it first
        root.right = build(mid + 1, hi)
        return root

    return build(0, len(inorder_vals))

