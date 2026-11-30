from heapq import merge
from math import inf


class Solution:
    """
    4. Median of Two Sorted Arrays

    Binary search the smaller array for a partition, which fixes the partition
    of the other one, until max of the left half <= min of the right half.

    left half     | right half
    ... left1     | right1 ...     nums1, split at i
    ... left2     | right2 ...     nums2, split at j

    The partition is right when left1 <= right2 and left2 <= right1.
    even: median = (max(left1, left2) + min(right1, right2)) / 2
    odd:  median = max(left1, left2), as the left half has the extra element

    An empty side is -inf on the left or inf on the right, so it passes any
    comparison.

    Time: O(log(min(m, n))) Space: O(1)
    translated from go/dsa/binary_search/median_of_two_sorted_arrays.go
    """

    def findMedianSortedArrays(self, nums1: list[int], nums2: list[int]) -> float:
        if len(nums1) > len(nums2):
            nums1, nums2 = nums2, nums1
        if not nums2:  # both are empty; -inf + inf would be nan
            return 0.0

        m, n = len(nums1), len(nums2)
        low, high = 0, m
        while low <= high:
            i = (low + high) // 2
            j = (m + n + 1) // 2 - i  # + 1 puts an odd length's median on the left

            left1 = nums1[i - 1] if i > 0 else -inf
            right1 = nums1[i] if i < m else inf
            left2 = nums2[j - 1] if j > 0 else -inf
            right2 = nums2[j] if j < n else inf

            if left1 > right2:  # search on the left, drop the right half
                high = i - 1
            elif left2 > right1:
                low = i + 1
            elif (m + n) % 2 == 0:
                return (max(left1, left2) + min(right1, right2)) / 2
            else:
                return float(max(left1, left2))
        return 0.0

    # Merge both arrays, then read the middle: O(m + n) time and space. Go
    # merges with two pointers; heapq.merge does the same for sorted inputs.
    def findMedianSortedArraysMerging(self, nums1: list[int], nums2: list[int]) -> float:
        merged = list(merge(nums1, nums2))
        if not merged:
            return 0.0
        mid = len(merged) // 2
        if len(merged) % 2 == 0:
            return (merged[mid - 1] + merged[mid]) / 2
        return float(merged[mid])
