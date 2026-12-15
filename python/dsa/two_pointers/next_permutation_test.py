"""
Unit tests for next_permutation.py — LeetCode 31
"""

import pytest

from dsa.two_pointers.next_permutation import Solution


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_nextPermutation in go/dsa/two_pointers/next_permutation_test.go
    ([1, 2, 3], [1, 3, 2]),
    ([3, 2, 1], [1, 2, 3]),  # last permutation wraps to first
    ([1, 1, 5], [1, 5, 1]),
    ([1], [1]),
    ([1, 2], [2, 1]),
    ([2, 1], [1, 2]),
    ([1, 3, 2], [2, 1, 3]),
    ([1, 2, 3, 6, 5, 4], [1, 2, 4, 3, 5, 6]),
    ([2, 2, 2], [2, 2, 2]),
    ([1, 5, 1], [5, 1, 1]),
])
def test_nextPermutation(nums, want):
    Solution().nextPermutation(nums)
    assert nums == want


@pytest.mark.parametrize("start, count", [
    ([1, 1, 2, 2, 3], 30),  # 5!/(2!·2!)
    ([1, 2, 3, 4, 5, 6, 7, 8], 40320),  # 8!
    ([0, 0, 0, 1], 4),
])
def test_nextPermutation_cycle(start, count):
    """Stepping from the sorted order visits every distinct permutation in
    increasing order and returns to the start after exactly count steps."""
    nums, prev, steps = list(start), list(start), 0
    while True:
        Solution().nextPermutation(nums)
        steps += 1
        if nums == start:
            break
        assert nums > prev and steps < count, (nums, prev)
        prev = list(nums)
    assert steps == count


def test_nextPermutation_large_inputs():
    # LeetCode's limit: 100 numbers
    nums = list(range(99, -1, -1))
    Solution().nextPermutation(nums)
    assert nums == list(range(100))  # the last permutation wraps to the first
    nums = list(range(100))
    Solution().nextPermutation(nums)
    assert nums == list(range(98)) + [99, 98]
