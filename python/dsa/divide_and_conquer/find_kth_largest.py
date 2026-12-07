"""
LeetCode divide and conquer problems: kth largest element

translated from go/dsa/divide_and_conquer/find_kth_largest.go
"""

import random


class Solution:
    """
    215. Kth Largest Element in an Array

    Given an integer array nums and an integer k, return the kth largest
    element in the array: the kth largest in sorted order, not the kth
    distinct element.

    Quickselect: partition around a pivot, then keep only the side that holds
    the answer. The pivot is random and the partition splits three ways, so
    neither sorted input nor a run of equal values forces the worst case.

    Time: O(n) expected; the O(n²) worst case needs every random pivot to be
    an extreme of its range
    Space: O(1), in place
    translated from go/dsa/divide_and_conquer/find_kth_largest.go
    """

    def findKthLargest(self, nums: list[int], k: int) -> int:
        target = len(nums) - k  # kth largest = (n-k)th smallest, 0-indexed
        left, right = 0, len(nums) - 1
        while True:
            lt, gt = self._partition(nums, left, right)
            if target < lt:
                right = lt - 1  # target is to the left
            elif target > gt:
                left = gt + 1  # target is to the right
            else:
                return nums[target]  # inside the block of values equal to the pivot

    # findKthLargestAlt: the same quickselect, counting ranks from the largest
    # (1-indexed) instead of turning k into an index from the left. Index i
    # holds rank n-i, so the pivot block [lt, gt] holds ranks n-gt through n-lt.
    def findKthLargestAlt(self, nums: list[int], k: int) -> int:
        n = len(nums)
        left, right = 0, n - 1
        while True:
            lt, gt = self._partition(nums, left, right)
            if k < n - gt:
                left = gt + 1  # need something larger, go right
            elif k > n - lt:
                right = lt - 1  # need something smaller, go left
            else:
                return nums[lt]

    @staticmethod
    def _partition(nums: list[int], left: int, right: int) -> tuple[int, int]:
        """
        Rearranges nums[left..right] around a random pivot into three blocks,
        less than it, equal to it and greater than it (the Dutch national
        flag), and returns the bounds [lt, gt] of the equal block.
        """
        pivot = nums[random.randint(left, right)]
        lt, i, gt = left, left, right
        while i <= gt:
            if nums[i] < pivot:
                nums[lt], nums[i] = nums[i], nums[lt]
                lt += 1
                i += 1
            elif nums[i] > pivot:
                nums[i], nums[gt] = nums[gt], nums[i]
                gt -= 1  # the value swapped in from gt is not examined yet
            else:
                i += 1
        return lt, gt
