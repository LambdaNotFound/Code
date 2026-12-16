"""Binary search tree: validation with bounds, a value-guided walk
(successor), insert and delete, and building a balanced tree from sorted
values. In-order traversal of a BST is sorted; the generator is in
../binary_tree/template.py.

Lines marked SLOT change from problem to problem.
"""

from math import inf


class TreeNode:
    """LeetCode's binary tree node."""

    def __init__(self, val: int = 0, left: "TreeNode | None" = None, right: "TreeNode | None" = None):
        self.val = val
        self.left = left
        self.right = right


def inorder(node: TreeNode | None) -> list[int]:
    """Values in sorted order (test helper)."""
    return inorder(node.left) + [node.val] + inorder(node.right) if node else []


def is_valid_bst(root: TreeNode | None) -> bool:
    """Every node strictly inside the bounds its ancestors set. 98.

    >>> bad = TreeNode(4, TreeNode(2, None, TreeNode(5)))  # 5 left of 4
    >>> is_valid_bst(sorted_array_to_bst([1, 2, 3, 4, 5])), is_valid_bst(bad)
    (True, False)
    """

    def valid(node: TreeNode | None, low: float, high: float) -> bool:
        if node is None:
            return True
        if not low < node.val < high:  # SLOT: <= if duplicates are allowed
            return False
        return valid(node.left, low, node.val) and valid(node.right, node.val, high)

    return valid(root, -inf, inf)


def successor(root: TreeNode | None, target: int) -> TreeNode | None:
    """Node with the smallest value > target; target need not exist. 285, 235.

    >>> root = sorted_array_to_bst([10, 20, 30, 40, 50])
    >>> successor(root, 20).val, successor(root, 25).val, successor(root, 50)
    (30, 30, None)
    """
    succ = None
    node = root
    while node:
        if target < node.val:  # SLOT: which side holds the answer
            succ, node = node, node.left
        else:
            node = node.right
    return succ


def insert(root: TreeNode | None, val: int) -> TreeNode:
    """Add val as a new leaf; return the root. 701.

    >>> inorder(insert(sorted_array_to_bst([2, 4, 6]), 5))
    [2, 4, 5, 6]
    """
    if root is None:
        return TreeNode(val)
    if val < root.val:
        root.left = insert(root.left, val)
    else:
        root.right = insert(root.right, val)
    return root


def delete(root: TreeNode | None, key: int) -> TreeNode | None:
    """Remove key if present; return the new root. 450.

    >>> root = sorted_array_to_bst([1, 2, 3, 4, 5, 6, 7])
    >>> root = delete(delete(delete(root, 4), 1), 9)
    >>> root.val, inorder(root), is_valid_bst(root)
    (5, [2, 3, 5, 6, 7], True)
    """
    if root is None:
        return None
    if key < root.val:
        root.left = delete(root.left, key)
    elif key > root.val:
        root.right = delete(root.right, key)
    elif root.left is None or root.right is None:
        return root.left or root.right
    else:
        succ = root.right
        while succ.left:
            succ = succ.left
        root.val = succ.val
        root.right = delete(root.right, succ.val)
    return root


def sorted_array_to_bst(nums: list[int]) -> TreeNode | None:
    """Height-balanced BST from sorted values. 108, 109, 1382.

    Indices instead of slices keep it O(n) rather than O(n log n).

    >>> root = sorted_array_to_bst([-10, -3, 0, 5, 9])
    >>> root.val, inorder(root)
    (0, [-10, -3, 0, 5, 9])
    """

    def build(lo: int, hi: int) -> TreeNode | None:  # nums[lo:hi]
        if lo == hi:
            return None
        mid = (lo + hi) // 2
        return TreeNode(nums[mid], build(lo, mid), build(mid + 1, hi))

    return build(0, len(nums))
