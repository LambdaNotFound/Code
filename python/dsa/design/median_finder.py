"""
LeetCode design problems: median of a data stream

translated from go/dsa/design/median_finder.go
"""

import heapq

"""
295. Find Median from Data Stream

Two heaps: small is a max-heap of the smaller half and large a min-heap of
the larger half. Every number passes through one heap into the other, which
keeps every number in small <= every number in large. small holds the extra
number when the count is odd, so its top is the median then. heapq only has
min-heaps, so small stores negated numbers.

Time: addNum O(log n), findMedian O(1)
Space: O(n)
translated from go/dsa/design/median_finder.go
"""


class MedianFinder:
    def __init__(self):
        self.small: list[int] = []  # max-heap, negated: the smaller half
        self.large: list[int] = []  # min-heap: the larger half

    def addNum(self, num: int) -> None:
        if (len(self.small) + len(self.large)) % 2 == 0:  # small gets the extra number
            heapq.heappush(self.small, -heapq.heappushpop(self.large, num))
        else:
            heapq.heappush(self.large, -heapq.heappushpop(self.small, -num))

    def findMedian(self) -> float:
        if (len(self.small) + len(self.large)) % 2 == 0:
            return (-self.small[0] + self.large[0]) / 2
        return float(-self.small[0])
