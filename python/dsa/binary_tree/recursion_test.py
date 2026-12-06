"""
Unit tests for recursion.py — LeetCode 100, 101, 110, 572 and 1145
"""

import pytest

from dsa.binary_tree.recursion import Solution
from dsa.utils import build_tree


@pytest.mark.parametrize("p, q, want", [
    # same cases as Test_isSameTree in go/dsa/binary_tree/recursion_test.go
    ([],        [],              True),
    ([1],       [],              False),
    ([1],       [1],             True),
    ([1],       [2],             False),
    ([1, 2, 3], [1, 2, 3],       True),
    ([1, 2],    [1, None, 2],    False),  # same values, different shape
    ([1, 2, 3], [1, 2, 4],       False),

    ([],        [1],             False),
    ([1, 2, 1], [1, 1, 2],       False),  # LeetCode example 3
])
def test_isSameTree(p, q, want):
    assert Solution().isSameTree(build_tree(p), build_tree(q)) is want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_isSymmetric in go/dsa/binary_tree/recursion_test.go;
    # LeetCode guarantees at least one node, so there is no empty case
    ([1, 2, 2, 3, 4, 4, 3],          True),
    ([1, 2, 2, None, 3, None, 3],    False),
    ([1],                            True),
    ([1, 2],                         False),
    ([1, 2, 2],                      True),
    ([1, 2, 3],                      False),

    ([1, 2, 2, 3, None, None, 3],    True),   # outer children mirror
    ([1, 2, 2, None, 3, 3],          True),   # inner children mirror
])
def test_isSymmetric(vals, want):
    assert Solution().isSymmetric(build_tree(vals)) is want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_isBalanced in go/dsa/binary_tree/recursion_test.go
    ([],                                    True),
    ([1],                                   True),
    ([3, 9, 20, None, None, 15, 7],         True),
    ([1, 2, None, 3],                       False),
    ([1, 3, 2, None, 4, None, None, None, 5], False),  # unbalanced left subtree
    ([1, 2, 3, None, None, None, 4, None, 5], False),  # unbalanced right subtree
    ([1, 2, 3, 4, 5, 6, 7],                 True),

    ([1, 2, 2, 3, None, None, 3, 4, None, None, 4], False),  # balanced at the root only
])
def test_isBalanced(vals, want):
    assert Solution().isBalanced(build_tree(vals)) is want


@pytest.mark.parametrize("root, sub, want", [
    # same cases as Test_isSubtree in go/dsa/binary_tree/recursion_test.go
    ([3, 4, 5, 1, 2],                                     [4, 1, 2], True),
    ([3, 4, 5, 1, 2, None, None, None, None, 0],          [4, 1, 2], False),
    ([1],                                                 [],        True),
    ([],                                                  [1],       False),
    ([1, 2, 3],                                           [1, 2, 3], True),
    ([1, 1],                                              [1],       True),   # match below a false start
    ([1, 2, None, 3],                                     [2],       False),  # the 2 has a child
])
def test_isSubtree(root, sub, want):
    assert Solution().isSubtree(build_tree(root), build_tree(sub)) is want


ELEVEN = list(range(1, 12))  # LeetCode example 1: a complete tree of 11 nodes


@pytest.mark.parametrize("vals, n, x, want", [
    # same cases as Test_btreeGameWinningMove in go/dsa/binary_tree/recursion_test.go
    ([1, 2, 3, 4, 5, 6],             6,  3, True),   # the parent side has 4 of 6
    ([1, 2, 3, 4, 5, 6],             6,  1, False),
    ([1, 2, 3],                      3,  1, False),
    ([1, None, 2, None, 3, None, 4], 4,  1, True),
    (ELEVEN,                         11, 3, True),
    (ELEVEN,                         11, 2, False),  # 4, 3 and 3 nodes: no majority
    (ELEVEN,                         11, 8, True),   # x is a leaf

    ([1, 2, 3],                      3,  2, True),   # blue takes the root's side
])
def test_btreeGameWinningMove(vals, n, x, want):
    assert Solution().btreeGameWinningMove(build_tree(vals), n, x) is want
