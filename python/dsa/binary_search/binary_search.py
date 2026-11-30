from bisect import bisect_left, bisect_right
from typing import List

"""
Lower bound, the first index where nums[i] >= target: bisect_left(nums, target)
Upper bound, the first index where nums[i] >  target: bisect_right(nums, target)

For a rotated sorted array, compare nums[mid] with nums[right] to determine
which half is sorted.

Am I looking for an exact value?
    YES → Template 1 (left <= right), return mid or -1
    NO  → Template 2 (left < right), finding a boundary
            │
            ├─ First position where condition holds?
            │       right = mid when true → return left
            │
            └─ Last position where condition holds?
                    left = mid+1 when true → return left-1
"""


# The isBadVersion API is already defined for you.
def isBadVersion(version: int) -> bool:
    pass


class Solution:
    """
    33. Search in Rotated Sorted Array

    search for exact match
    """

    def search(self, nums: List[int], target: int) -> int:
        if not nums:
            return -1

        left, right = 0, len(nums) - 1
        while left <= right:
            mid = left + (right - left) // 2
            if nums[mid] == target:
                return mid

            if nums[mid] < nums[right]:  # right half sorted
                if nums[mid] < target <= nums[right]:
                    left = mid + 1
                else:
                    right = mid - 1
            else:  # left half sorted
                if nums[left] <= target < nums[mid]:
                    right = mid - 1
                else:
                    left = mid + 1
        return -1

    """
    81. Search in Rotated Sorted Array II
    """

    def searchWithDuplicates(self, nums: List[int], target: int) -> bool:
        left, right = 0, len(nums) - 1
        while left <= right:
            mid = left + (right - left) // 2
            if nums[mid] == target:
                return True
            if nums[mid] < nums[right]:
                if nums[mid] < target <= nums[right]:
                    left = mid + 1
                else:
                    right = mid - 1
            elif nums[mid] == nums[right]:
                right -= 1  # eliminating one known non-target
            else:
                if nums[left] <= target < nums[mid]:
                    right = mid - 1
                else:
                    left = mid + 1
        return False

    """
    153. Find Minimum in Rotated Sorted Array

    search for a boundary

    Time: O(log n) Space: O(1)
    translated from go/dsa/binary_search/binary_search.go
    """

    def findMin(self, nums: List[int]) -> int:
        left, right = 0, len(nums) - 1
        while left < right:
            mid = (left + right) // 2
            if nums[mid] < nums[right]:  # min is in [left, mid]
                right = mid
            else:  # min is in (mid, right]
                left = mid + 1
        return nums[left]

    """
    154. Find Minimum in Rotated Sorted Array II
         (not necessarily with distinct values)

    When nums[mid] == nums[right], dropping nums[right] is safe: nums[mid] has
    the same value and is still in range.

    Time: O(log n), but O(n) when nearly all values are equal. Space: O(1)
    translated from go/dsa/binary_search/binary_search.go
    """

    def findMinWithDuplicates(self, nums: List[int]) -> int:
        left, right = 0, len(nums) - 1
        while left < right:
            mid = (left + right) // 2
            if nums[mid] < nums[right]:  # min is in [left, mid]
                right = mid
            elif nums[mid] == nums[right]:
                right -= 1
            else:  # min is in (mid, right]
                left = mid + 1
        return nums[left]

    """
    34. Find First and Last Position of Element in Sorted Array
             lower_bound
                       upper_bound

    Time: O(log n) Space: O(1)
    translated from go/dsa/binary_search/binary_search.go
    """

    def searchRange(self, nums: List[int], target: int) -> List[int]:
        first, last = -1, -1

        left, right = 0, len(nums)  # [0, len)
        while left < right:
            mid = (left + right) // 2
            if nums[mid] < target:  # lower bound: left is the first element >= target
                left = mid + 1
            else:
                right = mid
        if left < len(nums) and nums[left] == target:
            first = left

        left, right = 0, len(nums)
        while left < right:
            mid = (left + right) // 2
            if nums[mid] <= target:  # upper bound: left is the first element > target
                left = mid + 1
            else:
                right = mid
        # left - 1 is -1 when left is 0, and nums[-1] is the last element, so
        # check left first
        if left > 0 and nums[left - 1] == target:
            last = left - 1

        return [first, last]

    # The same two bounds from the standard library. They are equal exactly
    # when the target is missing, so one comparison covers every such case.
    def searchRangeBisect(self, nums: List[int], target: int) -> List[int]:
        lower, upper = bisect_left(nums, target), bisect_right(nums, target)
        return [lower, upper - 1] if lower < upper else [-1, -1]

    """
    278. First Bad Version

    search for a boundary
    """

    def firstBadVersion(self, n: int) -> int:
        left, right = 1, n
        while left < right:
            mid = left + (right - left) // 2
            if isBadVersion(mid):
                right = mid
            else:
                left = mid + 1
        return left

    """
    704. Binary Search

    Style 1': right is exclusive, so it moves to mid, not mid - 1.

    Time: O(log n) Space: O(1)
    translated from go/dsa/binary_search/binary_search.go
    """

    def binarySearch(self, nums: List[int], target: int) -> int:
        left, right = 0, len(nums)
        while left < right:
            mid = (left + right) // 2
            if nums[mid] == target:
                return mid
            if nums[mid] < target:
                left = mid + 1
            else:
                right = mid
        return -1

    """
    74. Search a 2D Matrix

    Read row by row, the matrix is one sorted array. divmod turns an index in
    that array into a row and a column.

    Time: O(log(m * n)) Space: O(1)
    translated from go/dsa/binary_search/binary_search.go
    """

    def searchMatrix(self, matrix: List[List[int]], target: int) -> bool:
        m, n = len(matrix), len(matrix[0])
        left, right = 0, m * n
        while left < right:
            mid = (left + right) // 2
            row, col = divmod(mid, n)
            if matrix[row][col] == target:
                return True
            if matrix[row][col] < target:
                left = mid + 1
            else:
                right = mid
        return False

    """
    240. Search a 2D Matrix II

    Integers in each row are sorted in ascending from left to right.
    Integers in each column are sorted in ascending from top to bottom.

    Start at the top-right: everything to the left is smaller and everything
    below is larger, so each comparison rules out a whole column or row.

    Time: O(m + n) Space: O(1)
    translated from go/dsa/binary_search/binary_search.go
    """

    def searchMatrix2(self, matrix: List[List[int]], target: int) -> bool:
        if not matrix or not matrix[0]:
            return False

        row, col = 0, len(matrix[0]) - 1
        while row < len(matrix) and col >= 0:
            if matrix[row][col] == target:
                return True
            if matrix[row][col] > target:
                col -= 1
            else:
                row += 1
        return False
