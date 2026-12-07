"""
LeetCode heap problems: smallest range covering elements from k lists

translated from go/dsa/heap/smallest_range.go
"""

import heapq


class Solution:
    """
    632. Smallest Range Covering Elements from K Lists

    The heap holds one number from each list; the range from its minimum to
    the largest of them covers every list. Advancing the list that holds the
    minimum is the only move that can shrink the range, so try each such range
    until a list runs out. Strictly smaller widths replace the best, so on a
    tie the earlier range, with the smaller start, stays.

    Time: O(N log k), N numbers in all
    Space: O(k)
    translated from go/dsa/heap/smallest_range.go
    """

    def smallestRange(self, nums: list[list[int]]) -> list[int]:
        heap = [(row[0], i, 0) for i, row in enumerate(nums)]  # (value, list, index)
        heapq.heapify(heap)
        high = max(row[0] for row in nums)
        best = [heap[0][0], high]
        while True:
            low, i, j = heapq.heappop(heap)
            if high - low < best[1] - best[0]:
                best = [low, high]
            if j + 1 == len(nums[i]):
                return best  # this list is used up
            following = nums[i][j + 1]
            heapq.heappush(heap, (following, i, j + 1))
            high = max(high, following)
