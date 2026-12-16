"""Prefix sums and their inverse, the difference array.

With prefix[i] the sum of the first i elements, any range sum is one
subtraction, and "a subarray ending here with property P" becomes "an
earlier prefix with a matching value", found with a dict. Lines marked SLOT
change from problem to problem.
"""

from collections import Counter
from itertools import accumulate


class NumArray:
    """Inclusive range sums in O(1); prefix has a leading 0. 303, 1480.

    >>> a = NumArray([-2, 0, 3, -5, 2, -1])
    >>> a.sum_range(0, 2), a.sum_range(2, 5), a.sum_range(0, 5)
    (1, -1, -3)
    """

    def __init__(self, nums: list[int]) -> None:
        self._prefix = list(accumulate(nums, initial=0))

    def sum_range(self, left: int, right: int) -> int:
        return self._prefix[right + 1] - self._prefix[left]


class NumMatrix:
    """Rectangle sums in O(1) by inclusion-exclusion. 304, 1314.

    >>> m = NumMatrix([[3, 0, 1, 4, 2], [5, 6, 3, 2, 1], [1, 2, 0, 1, 5], [4, 1, 0, 1, 7], [1, 0, 3, 0, 5]])
    >>> m.sum_region(2, 1, 4, 3), m.sum_region(1, 1, 2, 2), m.sum_region(1, 2, 2, 4)
    (8, 11, 12)
    """

    def __init__(self, m: list[list[int]]) -> None:
        p = [[0] * (len(m[0]) + 1) for _ in range(len(m) + 1)]
        for r, row in enumerate(m):
            for c, v in enumerate(row):
                p[r + 1][c + 1] = v + p[r][c + 1] + p[r + 1][c] - p[r][c]
        self._p = p

    def sum_region(self, r1: int, c1: int, r2: int, c2: int) -> int:
        p = self._p
        return p[r2 + 1][c2 + 1] - p[r1][c2 + 1] - p[r2 + 1][c1] + p[r1][c1]


def subarray_sum(nums: list[int], k: int) -> int:
    """Count subarrays summing to k via counts of earlier prefixes. 560, 930, 974, 437.

    >>> subarray_sum([1, 1, 1], 2), subarray_sum([1, 2, 3], 3), subarray_sum([1, -1, 0], 0)
    (2, 2, 3)
    """
    seen = Counter({0: 1})  # the empty prefix
    count = total = 0
    for x in nums:
        total += x
        count += seen[total - k]  # SLOT: the partner prefix
        seen[total] += 1
    return count


def find_max_length(nums: list[int]) -> int:
    """Longest subarray with equal 0s and 1s; first index of each balance. 525, 325, 523.

    >>> find_max_length([0, 1]), find_max_length([0, 1, 0]), find_max_length([0, 1, 1, 1, 1, 1, 0, 0, 0])
    (2, 2, 6)
    """
    first = {0: -1}  # balance -> first index it appeared at
    best = balance = 0
    for i, x in enumerate(nums):
        balance += 1 if x == 1 else -1  # SLOT: what the prefix tracks
        best = max(best, i - first.setdefault(balance, i))
    return best


def product_except_self(nums: list[int]) -> list[int]:
    """Product of all other elements without division; prefix then suffix pass. 238.

    >>> product_except_self([1, 2, 3, 4]), product_except_self([-1, 1, 0, -3, 3])
    ([24, 12, 8, 6], [0, 0, 9, 0, 0])
    """
    out = [1] * len(nums)
    left = 1
    for i, x in enumerate(nums):
        out[i] = left
        left *= x
    right = 1
    for i in reversed(range(len(nums))):
        out[i] *= right
        right *= nums[i]
    return out


def range_add(n: int, updates: list[list[int]]) -> list[int]:
    """Apply [start, end, inc] updates with a difference array. 370, 1109, 1094.

    >>> range_add(5, [[1, 3, 2], [2, 4, 3], [0, 2, -2]])
    [-2, 0, 3, 5, 3]
    """
    diff = [0] * (n + 1)
    for start, end, inc in updates:
        diff[start] += inc
        diff[end + 1] -= inc
    return list(accumulate(diff[:n]))
