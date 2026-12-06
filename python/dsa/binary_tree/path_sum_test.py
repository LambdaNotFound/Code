"""
Unit tests for path_sum.py — LeetCode 124 and 113
"""

import pytest

from dsa.binary_tree.path_sum import Solution
from dsa.utils import build_tree

LEETCODE_113 = [5, 4, 8, 11, None, 13, 4, 7, 2, None, None, 5, 1]


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_maxPathSum in go/dsa/binary_tree/path_sum_test.go
    ([1, 2, 3],                                         6),
    ([-10, 9, 20, None, None, 15, 7],                   42),
    ([5],                                               5),
    ([-1, -2, -3],                                      -1),  # all negative: one node
    ([-3, None, 1],                                     1),
    ([5, 4, 8, 11, None, 13, 4, 2, 7, None, None, None, 1], 48),

    ([2, -1],                                           2),   # a negative child is dropped
    ([-2, 1],                                           1),   # the best path skips the root
    ([1, -2, 3],                                        4),
])
def test_maxPathSum(vals, want):
    assert Solution().maxPathSum(build_tree(vals)) == want


@pytest.mark.parametrize("vals, target, want", [
    # same cases as Test_pathSum_rootToLeaf in go/dsa/binary_tree/path_sum_test.go
    ([],                                5,  []),
    ([5],                               5,  [[5]]),
    ([1],                               5,  []),
    (LEETCODE_113,                      22, [[5, 4, 11, 2], [5, 8, 4, 5]]),
    ([5, None, 8, None, 4, None, 1],    17, []),  # 17 is reached above the leaf
    ([-2, None, -3],                    -5, [[-2, -3]]),
    ([3, 2, 2],                         5,  [[3, 2], [3, 2]]),

    ([1, 2, 3],                         5,  []),
    ([1, 2],                            1,  []),  # the root is not a leaf
    ([0, 1, 1],                         1,  [[0, 1], [0, 1]]),
])
def test_pathSum(vals, target, want):
    assert sorted(Solution().pathSum(build_tree(vals), target)) == sorted(want)
