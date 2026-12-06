"""
LeetCode design problems: range sum query

translated from go/dsa/design/range_sum_query.go
"""

from itertools import accumulate

"""
303. Range Sum Query - Immutable

Prefix sums: prefix_sum[i] is the sum of nums[:i], so a range sum is one
subtraction.

Time: constructor O(n), sumRange O(1)
Space: O(n)
translated from go/dsa/design/range_sum_query.go
"""


class NumArray:
    def __init__(self, nums: list[int]):
        self.prefix_sum = list(accumulate(nums, initial=0))

    def sumRange(self, left: int, right: int) -> int:
        return self.prefix_sum[right + 1] - self.prefix_sum[left]
