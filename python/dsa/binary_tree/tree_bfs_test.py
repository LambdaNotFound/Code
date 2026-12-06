"""
Unit tests for tree_bfs.py — LeetCode 199, 102, 103, 863 and 958

Go's tests write trees heap-indexed (buildTreeLevelOrder in
go/dsa/binary_tree/tree_bfs_test.go); the cases here are the same trees in
LeetCode's format.
"""

import pytest

from dsa.binary_tree.tree_bfs import Solution
from dsa.utils import build_tree, find_node


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_rightSideView in go/dsa/binary_tree/tree_bfs_test.go
    ([1, 2, 3, None, 5, None, 4],    [1, 3, 4]),
    ([1],                            [1]),
    ([1, 2, None, 3, None, 4],       [1, 2, 3, 4]),  # left-skewed
    ([1, None, 2, None, 3],          [1, 2, 3]),     # right-skewed
    ([1, 2, 3, 4, 5, 6, 7],          [1, 3, 7]),
    ([],                             []),

    ([1, None, 3],                   [1, 3]),
    ([1, 2, 3, 4],                   [1, 3, 4]),     # the deepest node is on the left
])
def test_rightSideView(vals, want):
    assert Solution().rightSideView(build_tree(vals)) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_levelOrder in go/dsa/binary_tree/tree_bfs_test.go
    ([3, 9, 20, None, None, 15, 7],  [[3], [9, 20], [15, 7]]),
    ([1],                            [[1]]),
    ([1, 2, None, 3, None, 4],       [[1], [2], [3], [4]]),
    ([1, None, 2, None, 3],          [[1], [2], [3]]),
    ([1, 2, 3, 4, 5, 6, 7],          [[1], [2, 3], [4, 5, 6, 7]]),
    ([1, 2, 3, None, 5, None, 4],    [[1], [2, 3], [5, 4]]),
    ([],                             []),
])
def test_levelOrder(vals, want):
    assert Solution().levelOrder(build_tree(vals)) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_zigzagLevelOrder in go/dsa/binary_tree/tree_bfs_test.go
    ([3, 9, 20, None, None, 15, 7],  [[3], [20, 9], [15, 7]]),
    ([1],                            [[1]]),
    ([],                             []),
    ([1, 2, 3, 4, 5, 6, 7],          [[1], [3, 2], [4, 5, 6, 7]]),
    ([1, 2, 3],                      [[1], [3, 2]]),

    (list(range(1, 16)),             [[1], [3, 2], [4, 5, 6, 7], list(range(15, 7, -1))]),
])
def test_zigzagLevelOrder(vals, want):
    assert Solution().zigzagLevelOrder(build_tree(vals)) == want


@pytest.mark.parametrize("method", ["distanceK", "distanceKClaude"])
@pytest.mark.parametrize("vals, target, k, want", [
    # same cases as Test_distanceK in go/dsa/binary_tree/tree_bfs_test.go
    ([3, 5, 1, 6, 2, 0, 8, None, None, 7, 4], 5, 2, [7, 4, 1]),
    ([1, 2, 3],                               1, 0, [1]),
    ([1, 2],                                  1, 5, []),
    ([1, 2, 3, 4],                            2, 1, [4, 1]),  # one below, one through the parent
    ([1, 2, None, 3, None, 4],                4, 2, [2]),

    ([1],                                     1, 3, []),      # LeetCode example 2
    ([3, 5, 1, 6, 2, 0, 8, None, None, 7, 4], 7, 4, [1]),     # up three, down one
])
def test_distanceK(method, vals, target, k, want):
    root = build_tree(vals)
    got = getattr(Solution(), method)(root, find_node(root, target), k)
    assert sorted(got) == sorted(want)


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_isCompleteTree in go/dsa/binary_tree/tree_bfs_test.go
    ([1, 2, 3, 4, 5, 6],             True),
    ([1, 2, 3, 4, 5, None, 7],       False),
    ([1],                            True),
    ([1, 2],                         True),
    ([1, None, 2],                   False),
    ([1, 2, 3, 4, 5, 6, 7],          True),
    ([1, 2, 3, None, 5],             False),
    ([1, 2, 3, 4],                   True),

    ([1, 2, 3, 4, 5, 6, 7, 8, None, 9], False),  # a gap on the last level
])
def test_isCompleteTree(vals, want):
    assert Solution().isCompleteTree(build_tree(vals)) is want
