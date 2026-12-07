"""
LeetCode heap problems: find median from data stream

translated from go/dsa/heap/median_finder.go
"""

import heapq

"""
295. Find Median from Data Stream

small, a max-heap of negated values, holds the smaller half and large, a
min-heap, the larger half, with small one larger after an odd count. Each new
number passes through one heap into the other, which keeps every value in
small at most every value in large.

Time: O(log n) for addNum, O(1) for findMedian
Space: O(n)
translated from go/dsa/heap/median_finder.go
"""


class MedianFinder:
    def __init__(self):
        self.small: list[int] = []  # negated: the max of the smaller half on top
        self.large: list[int] = []

    def addNum(self, num: int) -> None:
        if len(self.small) == len(self.large):
            heapq.heappush(self.small, -heapq.heappushpop(self.large, num))
        else:
            heapq.heappush(self.large, -heapq.heappushpop(self.small, -num))

    def findMedian(self) -> float:
        if len(self.small) > len(self.large):
            return float(-self.small[0])
        return (-self.small[0] + self.large[0]) / 2
