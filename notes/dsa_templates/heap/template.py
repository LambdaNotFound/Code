"""Priority queues with heapq: top k with a size-k heap, k-way merge, and two
heaps for a running median.

heapq is a min-heap over a plain list. For a max-heap, push negated keys.
Push tuples to order by several keys, and put a unique tie-breaker (an
index) before any field that can't be compared. heapq.nlargest,
heapq.nsmallest and heapq.merge are the standard library shortcuts.
Lines marked SLOT change from problem to problem.
"""

import heapq


def kth_largest(nums: list[int], k: int) -> int:
    """kth largest value with a size-k min-heap, O(n log k). 215, 703, 347, 973.

    >>> kth_largest([3, 2, 1, 5, 6, 4], 2), kth_largest([3, 2, 3, 1, 2, 4, 5, 5, 6], 4)
    (5, 4)
    """
    heap: list[int] = []
    for v in nums:
        if len(heap) < k:
            heapq.heappush(heap, v)  # SLOT: the ordering key
        elif v > heap[0]:
            heapq.heapreplace(heap, v)  # pop the smallest and push v, in one step
    return heap[0]


def merge_k_sorted(lists: list[list[int]]) -> list[int]:
    """Merge k sorted lists with one cursor per list, O(n log k). 23, 373, 378, 632.

    >>> merge_k_sorted([[1, 4, 5], [1, 3, 4], [2, 6], []])
    [1, 1, 2, 3, 4, 4, 5, 6]
    """
    heap = [(lst[0], i, 0) for i, lst in enumerate(lists) if lst]  # (value, list, index)
    heapq.heapify(heap)
    out: list[int] = []
    while heap:
        val, i, j = heapq.heappop(heap)
        out.append(val)  # SLOT: what to do with the current minimum
        if j + 1 < len(lists[i]):
            heapq.heappush(heap, (lists[i][j + 1], i, j + 1))
    return out


class MedianFinder:
    """Running median: low is a max-heap (negated) of the smaller half, high a
    min-heap of the larger half; len(low) is len(high) or one more. 295, 480.

    >>> m = MedianFinder()
    >>> m.add_num(1); m.add_num(2); m.find_median()
    1.5
    >>> m.add_num(3); m.find_median()
    2
    """

    def __init__(self) -> None:
        self.low: list[int] = []  # negated
        self.high: list[int] = []

    def add_num(self, x: int) -> None:
        # Route x through low so low's largest moves up; low stays <= high.
        heapq.heappush(self.high, -heapq.heappushpop(self.low, -x))
        if len(self.high) > len(self.low):
            heapq.heappush(self.low, -heapq.heappop(self.high))

    def find_median(self) -> float:
        if len(self.low) > len(self.high):
            return -self.low[0]
        return (-self.low[0] + self.high[0]) / 2
