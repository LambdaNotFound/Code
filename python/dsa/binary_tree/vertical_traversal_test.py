"""
Unit tests for vertical_traversal.py — LeetCode 987
"""

import pytest

from dsa.binary_tree.vertical_traversal import Solution
from dsa.utils import build_tree


@pytest.mark.parametrize("method", ["verticalTraversal", "verticalTraversalBFS"])
@pytest.mark.parametrize("vals, want", [
    # same cases as TestVerticalTraversal in go/dsa/binary_tree/vertical_traversal_test.go
    ([],                             []),
    ([1],                            [[1]]),
    ([3, 9, 20, None, None, 15, 7],  [[9], [3, 15], [20], [7]]),
    ([1, 2, 3, 4, 5, 6, 7],          [[4], [2], [1, 5, 6], [3], [7]]),  # 5 and 6 tie: by value
    ([1, 2, None, None, 3],          [[2], [1, 3]]),

    ([1, 2, 3, 4, 6, 5, 7],          [[4], [2], [1, 5, 6], [3], [7]]),  # LeetCode example 3
    ([1, 2, 3, None, 4, 5],          [[2], [1, 4, 5], [3]]),            # rows before values
])
def test_verticalTraversal(method, vals, want):
    assert getattr(Solution(), method)(build_tree(vals)) == want
