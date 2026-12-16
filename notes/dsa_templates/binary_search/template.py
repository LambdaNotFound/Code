"""Binary search: lower bound on a sorted list, first true over a monotone
predicate (search on the answer), and search and minimum in a rotated list.

Lines marked SLOT change from problem to problem. The standard library has
bisect.bisect_left / bisect_right, and since 3.10 both take key=.
"""

from collections.abc import Callable


def lower_bound(nums: list[int], target: int) -> int:
    """First index i with nums[i] >= target, else len(nums). 34, 35, 704.

    Half-open [lo, hi); for the upper bound, change >= to >.

    >>> lower_bound([1, 3, 3, 5], 3), lower_bound([1, 3, 3, 5], 4), lower_bound([1, 3, 3, 5], 9)
    (1, 3, 4)
    """
    lo, hi = 0, len(nums)
    while lo < hi:
        mid = (lo + hi) // 2  # Python ints don't overflow
        if nums[mid] >= target:  # SLOT: the predicate, False…False True…True
            hi = mid
        else:
            lo = mid + 1
    return lo


def first_true(lo: int, hi: int, pred: Callable[[int], bool]) -> int:
    """Smallest x in [lo, hi] with pred(x), else hi + 1. 875, 1011, 410, 475.

    pred must be monotone. Binary search on the answer.

    >>> piles, h = [3, 6, 7, 11], 8
    >>> first_true(1, max(piles), lambda k: sum(-(-p // k) for p in piles) <= h)
    4
    """
    hi += 1  # half-open [lo, hi)
    while lo < hi:
        mid = (lo + hi) // 2
        if pred(mid):
            hi = mid
        else:
            lo = mid + 1
    return lo


def search_rotated(nums: list[int], target: int) -> int:
    """Index of target in a rotated sorted list of distinct values, else -1. 33, 81.

    >>> search_rotated([4, 5, 6, 7, 0, 1, 2], 0), search_rotated([4, 5, 6, 7, 0, 1, 2], 3)
    (4, -1)
    """
    lo, hi = 0, len(nums) - 1
    while lo <= hi:
        mid = (lo + hi) // 2
        if nums[mid] == target:
            return mid
        if nums[lo] <= nums[mid]:  # left half sorted
            if nums[lo] <= target < nums[mid]:
                hi = mid - 1
            else:
                lo = mid + 1
        elif nums[mid] < target <= nums[hi]:  # right half sorted
            lo = mid + 1
        else:
            hi = mid - 1
    return -1


def find_min_rotated(nums: list[int]) -> int:
    """Minimum of a rotated sorted list of distinct values. 153, 154.

    >>> find_min_rotated([3, 4, 5, 1, 2]), find_min_rotated([11, 13, 15, 17])
    (1, 11)
    """
    lo, hi = 0, len(nums) - 1
    while lo < hi:
        mid = (lo + hi) // 2
        if nums[mid] > nums[hi]:  # the drop is right of mid
            lo = mid + 1
        else:
            hi = mid
    return nums[lo]
