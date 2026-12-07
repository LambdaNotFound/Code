"""
LeetCode heap problems: kth largest element

translated from go/dsa/heap/find_kth_largest.go
"""

import heapq


class Solution:
    """
    215. Kth Largest Element in an Array

    Keep the k largest values seen in a min-heap: once it holds k, heappushpop
    adds a value and drops the smallest in one step, leaving the kth largest on
    top. heapq.nlargest(k, nums)[-1] does the same in one call.
    divide_and_conquer/find_kth_largest.py has the O(n) quickselect.

    Time: O(n log k)
    Space: O(k)
    translated from go/dsa/heap/find_kth_largest.go
    """

    def findKthLargest(self, nums: list[int], k: int) -> int:
        top: list[int] = []
        for num in nums:
            if len(top) < k:
                heapq.heappush(top, num)
            else:
                heapq.heappushpop(top, num)
        return top[0]
