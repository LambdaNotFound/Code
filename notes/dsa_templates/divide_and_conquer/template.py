"""Divide and conquer (split / solve / combine): merge sort, where the
combine step does the work, and quicksort and quickselect, where the split
step does it.

Lines marked SLOT change from problem to problem. Index ranges [lo, hi)
instead of slices: a Python slice copies, which turns O(n) work per level
into extra allocation. list.sort() (Timsort) is what to call outside an
interview.
"""

import random


def merge_sort(nums: list[int]) -> list[int]:
    """Sorted copy of nums; stable. 912, 148, 315, 493.

    >>> merge_sort([5, 2, 3, 1])
    [1, 2, 3, 5]
    """
    if len(nums) <= 1:
        return nums[:]
    mid = len(nums) // 2
    left, right = merge_sort(nums[:mid]), merge_sort(nums[mid:])
    merged: list[int] = []
    i = j = 0
    while i < len(left) and j < len(right):
        if left[i] <= right[j]:  # <= keeps equal elements in order (stable)
            merged.append(left[i])
            i += 1
        else:  # SLOT: right[j] < left[i:], so count cross pairs here
            merged.append(right[j])
            j += 1
    merged += left[i:]
    merged += right[j:]
    return merged


def partition3(nums: list[int], lo: int, hi: int, pivot: int) -> tuple[int, int]:
    """Rearrange nums[lo:hi] into < | == | > pivot; return the == block [lt, gt)."""
    lt, i, gt = lo, lo, hi
    while i < gt:
        if nums[i] < pivot:
            nums[lt], nums[i] = nums[i], nums[lt]
            lt += 1
            i += 1
        elif nums[i] > pivot:
            gt -= 1
            nums[i], nums[gt] = nums[gt], nums[i]
        else:
            i += 1
    return lt, gt


def quick_sort(nums: list[int], lo: int = 0, hi: int | None = None) -> None:
    """Sort nums in place: random pivot, three-way partition. 912, 75.

    >>> nums = [5, 1, 1, 2, 0, 0, 5, 5]
    >>> quick_sort(nums)
    >>> nums
    [0, 0, 1, 1, 2, 5, 5, 5]
    """
    if hi is None:
        hi = len(nums)
    while hi - lo > 1:
        lt, gt = partition3(nums, lo, hi, nums[random.randrange(lo, hi)])
        # Recurse on the smaller side and loop on the larger: O(log n) depth.
        if lt - lo < hi - gt:
            quick_sort(nums, lo, lt)
            lo = gt
        else:
            quick_sort(nums, gt, hi)
            hi = lt


def quick_select(nums: list[int], k: int) -> int:
    """The kth smallest value (k from 0), O(n) expected. 215, 973, 347.

    >>> nums = [3, 2, 3, 1, 2, 4, 5, 5, 6]
    >>> quick_select(nums, len(nums) - 4)  # 215: the 4th largest
    4
    """
    lo, hi = 0, len(nums)
    while True:
        lt, gt = partition3(nums, lo, hi, nums[random.randrange(lo, hi)])  # SLOT: order by a key
        if k < lt:
            hi = lt
        elif k >= gt:
            lo = gt
        else:
            return nums[k]
