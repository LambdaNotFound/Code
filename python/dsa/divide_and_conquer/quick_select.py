"""
QuickSelect; not a LeetCode problem

translated from go/dsa/divide_and_conquer/quick_select.go
"""


def quick_select(nums: list[int], k: int) -> int:
    """
    QuickSelect

    Returns the k-th smallest element (0-indexed) of nums, reordering nums in
    place. The textbook version: the last element is the pivot, and only the
    side holding k is searched further. findKthLargest in
    find_kth_largest.py is the hardened version, with a random pivot and a
    three-way split.

    Go recurses into the side holding k. That call is the last thing it does,
    so here it is a loop: sorted input would otherwise nest one call per
    element and pass Python's recursion limit of 1,000.

    Time: O(n) on average, O(n²) worst case, as on sorted input with a
    last-element pivot
    Space: O(1)
    translated from go/dsa/divide_and_conquer/quick_select.go (QuickSelect)
    """
    lo, hi = 0, len(nums) - 1
    while lo < hi:
        # partition: last element as pivot, ending at its final sorted index p
        pivot, p = nums[hi], lo
        for j in range(lo, hi):
            if nums[j] <= pivot:
                nums[p], nums[j] = nums[j], nums[p]
                p += 1
        nums[p], nums[hi] = nums[hi], nums[p]

        if k == p:
            return nums[p]
        if k < p:
            hi = p - 1
        else:
            lo = p + 1
    return nums[lo]
