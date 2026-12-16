"""Tree DP: each subtree returns a tuple, one answer per state of its root, and
the parent combines its children's tuples in post-order.

LeetCode trees reach 10^4 nodes, deep enough to break Python's recursion
limit when skewed, so the traversal is an explicit post-order stack.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class TreeNode:
    val: int = 0
    left: TreeNode | None = None
    right: TreeNode | None = None


def rob_tree(root: TreeNode | None) -> int:
    """No two linked houses robbed: each node returns (take, skip). 337, 968.

    >>> a = TreeNode(3, TreeNode(2, None, TreeNode(3)), TreeNode(3, None, TreeNode(1)))
    >>> b = TreeNode(3, TreeNode(4, TreeNode(1), TreeNode(3)), TreeNode(5, None, TreeNode(1)))
    >>> rob_tree(a), rob_tree(b), rob_tree(None)
    (7, 9, 0)
    >>> chain = None
    >>> for v in range(5000):  # a skewed tree deeper than the recursion limit
    ...     chain = TreeNode(v % 3, chain)
    >>> rob_tree(chain) > 0
    True
    """
    if root is None:
        return 0
    states: dict[int, tuple[int, int]] = {}  # id(node) -> (take, skip)
    stack: list[tuple[TreeNode, bool]] = [(root, False)]
    while stack:
        node, children_done = stack.pop()
        if not children_done:
            stack.append((node, True))  # revisit after both children
            stack.extend((child, False) for child in (node.left, node.right) if child)
            continue
        lt, ls = states.pop(id(node.left), (0, 0))
        rt, rs = states.pop(id(node.right), (0, 0))
        states[id(node)] = (node.val + ls + rs, max(lt, ls) + max(rt, rs))  # SLOT: combine
    return max(states[id(root)])
