"""
Unit tests for rotate_array.py — LeetCode 189: Rotate Array
"""

import pytest

from dsa.array.rotate_array import Solution

METHODS = ["rotate", "rotateSlicing"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("nums, k, want", [
    # same cases as Test_rotateArray in go/dsa/array/rotate_array_test.go
    ([1, 2, 3, 4, 5, 6, 7], 3, [5, 6, 7, 1, 2, 3, 4]),
    ([-1, -100, 3, 99],     2, [3, 99, -1, -100]),
    ([1, 2, 3],             0, [1, 2, 3]),
    ([1, 2, 3],             3, [1, 2, 3]),
    ([1, 2, 3],             5, [2, 3, 1]),  # 5 % 3 = 2 right-rotations
    ([42],                  7, [42]),
    ([1, 2],                1, [2, 1]),
])
def test_rotate(method, nums, k, want):
    nums = list(nums)  # the parametrize list is shared between both methods
    assert getattr(Solution(), method)(nums, k) is None
    assert nums == want
