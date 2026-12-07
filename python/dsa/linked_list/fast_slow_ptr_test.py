"""
Unit tests for fast_slow_ptr.py — LeetCode 143, 234
"""

import random

import pytest

from dsa.linked_list.fast_slow_ptr import Solution
from dsa.utils import build_list, list_to_vals


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_reorderList in go/dsa/linked_list/fast_slow_ptr_test.go
    ([1, 2, 3, 4, 5], [1, 5, 2, 4, 3]),
    ([1, 2, 3, 4], [1, 4, 2, 3]),
    ([1, 2], [1, 2]),
    ([1], [1]),
    ([1, 2, 3], [1, 3, 2]),
])
def test_reorder_list(vals, want):
    head = build_list(vals)
    Solution().reorderList(head)  # in place
    assert list_to_vals(head) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_isPalindrome in go/dsa/linked_list/fast_slow_ptr_test.go
    ([1, 2, 1], True),
    ([1, 2, 2, 1], True),
    ([1, 2, 3], False),
    ([5], True),
    ([1, 1], True),
    ([1, 2], False),
    ([1, 2, 3, 2, 1], True),
])
def test_is_palindrome(vals, want):
    head = build_list(vals)
    assert Solution().isPalindrome(head) is want
    assert list_to_vals(head) == vals, "the list must come back whole"


def test_matches_list_operations():
    rng = random.Random(143)
    for _ in range(300):
        vals = [rng.randint(0, 1) for _ in range(rng.randint(1, 12))]  # 0s and 1s, so palindromes are common
        n = len(vals)
        reordered = [vals[i // 2] if i % 2 == 0 else vals[n - 1 - i // 2] for i in range(n)]
        head = build_list(vals)
        Solution().reorderList(head)
        assert list_to_vals(head) == reordered, vals

        head = build_list(vals)
        assert Solution().isPalindrome(head) is (vals == vals[::-1]), vals
        assert list_to_vals(head) == vals, vals
