"""
Unit tests for path_sum.py — Path Sum III (LeetCode 437)
"""

import random

import pytest

from dsa.prefix_sum.path_sum import Solution
from dsa.types import TreeNode
from dsa.utils import build_tree


@pytest.mark.parametrize("values, targetSum, want", [
    # LeetCode examples
    ([10, 5, -3, 3, 2, None, 11, 3, -2, None, 1], 8,  3),
    ([5, 4, 8, 11, None, 13, 4, 7, 2, None, None, 5, 1], 22, 3),

    # Empty tree
    ([], 0, 0),

    # Single node equals target
    ([5], 5, 1),

    # Single node does not equal target
    ([1], 5, 0),

    # Root-only, target is zero
    ([0], 0, 1),

    # Two paths: [1,2] and [3]
    ([1, 2, 3], 3,   2),

    # Only [1]: [-2,3] sums to 1 but is not a downward path from root
    ([1, -2, 3], 1,  1),

    # Target not reachable
    ([1, 2, 3], 100, 0),

    # Negative target: [-1,-2] and [-3]
    ([-1, -2, -3], -3, 2),

    # All zeros: single nodes (3) + two-node paths root->left, root->right (2)
    ([0, 0, 0], 0, 5),

    # from Test_pathSum in go/dsa/prefix_sum/path_sum_test.go
    ([], 5, 0),
    ([1], 0, 0),
    ([0, 1, -1], 0, 1),
])
def test_path_sum(values, targetSum, want):
    root = build_tree(values)
    assert Solution().pathSum(root, targetSum) == want


def path_sum_naive(root, target):
    """Start a walk at every node and follow every downward path from it."""
    def from_node(node, total):
        if not node:
            return 0
        total += node.val
        return (total == target) + from_node(node.left, total) + from_node(node.right, total)

    if not root:
        return 0
    return from_node(root, 0) + path_sum_naive(root.left, target) + path_sum_naive(root.right, target)


def random_tree(rng, n, max_abs):
    """Hang each new node on a free child slot of a random node."""
    if n == 0:
        return None
    nodes = [TreeNode(rng.randint(-max_abs, max_abs))]
    while len(nodes) < n:
        parent = rng.choice(nodes)
        side = "left" if rng.random() < 0.5 else "right"
        if getattr(parent, side) is None:
            child = TreeNode(rng.randint(-max_abs, max_abs))
            setattr(parent, side, child)
            nodes.append(child)
    return nodes[0]


def test_path_sum_matches_naive():
    rng = random.Random(437)
    for _ in range(300):
        root = random_tree(rng, rng.randint(0, 40), 5)
        target = rng.randint(-5, 5)
        assert Solution().pathSum(root, target) == path_sum_naive(root, target)


def test_path_sum_large():
    # 1000 random nodes, LeetCode's limit
    root = random_tree(random.Random(1), 1000, 3)
    assert Solution().pathSum(root, 2) == path_sum_naive(root, 2)

    # A chain of 500 nodes of 10^9, then 500 of -10^9, as in Go: each prefix
    # sum below the peak repeats once. 1000 levels is deeper than Python's
    # default recursion limit of 1000 frames.
    assert Solution().pathSum(chain(1000), 0) == 500


def chain(n):
    """n nodes down right children: n/2 of 10^9, then n/2 of -10^9."""
    root = node = TreeNode(10**9)
    for i in range(1, n):
        node.right = TreeNode(10**9 if i < n // 2 else -(10**9))
        node = node.right
    return root


def test_path_sum_any_depth():
    # The stack replaces recursion, so depth is bounded only by memory.
    assert Solution().pathSum(chain(100_000), 0) == 50_000
