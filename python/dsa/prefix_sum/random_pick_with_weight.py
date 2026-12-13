"""
LeetCode prefix sum problems: random pick with weight

translated from go/dsa/prefix_sum/random_pick_with_weight.go
"""

import random
from bisect import bisect_right
from itertools import accumulate

"""
528. Random Pick with Weight

prefixSum + binarySearch: lay the weights end to end on [0, total), so index
i owns the w[i] integers in [prefix_sum[i], prefix_sum[i+1]). Draw r
uniformly from [0, total) and binary-search for the range that holds it.

w          [1,  3,        2]
prefixSum  [0,  1,        4,     6]
r           0 | 1  2  3 | 4  5
index       0 |    1    |   2

Time: O(n) to build, O(log n) per pick
Space: O(n)
translated from go/dsa/prefix_sum/random_pick_with_weight.go
"""


class Solution:
    def __init__(self, w: list[int]):
        # prefix_sum[i] = w[0] + ... + w[i-1]
        self.prefix_sum = list(accumulate(w, initial=0))

    def pickIndex(self) -> int:
        return self._index_for(random.randrange(self.prefix_sum[-1]))

    def _index_for(self, r: int) -> int:
        # the last i with prefix_sum[i] <= r: bisect_right finds the first
        # prefix_sum[i] > r. Weights are at least 1, so no range is empty.
        return bisect_right(self.prefix_sum, r) - 1
