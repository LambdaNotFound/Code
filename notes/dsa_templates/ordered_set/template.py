"""Sorted containers on top of bisect: floor and ceiling in O(log n), inserts
and removes O(n) because the list shifts.

The standard library has no balanced tree. sortedcontainers.SortedList
has faster inserts where it is installed (this repo does not depend on it)
and the same bisect_left/bisect_right API. Lines marked SLOT change from
problem to problem.
"""

from bisect import bisect_left, bisect_right, insort


class SortedMultiset:
    """Sorted list with duplicates kept.

    >>> m = SortedMultiset([5, 1, 3, 3, 9])
    >>> m.min(), m.max(), len(m)
    (1, 9, 5)
    >>> m.floor(4), m.ceiling(4), m.floor(0)
    (3, 5, None)
    >>> m.remove(3), m.remove(4), len(m)
    (True, False, 4)
    """

    def __init__(self, items: list[int] | None = None) -> None:
        self._a = sorted(items or [])

    def __len__(self) -> int:
        return len(self._a)

    def add(self, x: int) -> None:
        insort(self._a, x)

    def remove(self, x: int) -> bool:
        i = bisect_left(self._a, x)
        if i < len(self._a) and self._a[i] == x:
            del self._a[i]
            return True
        return False

    def min(self) -> int:
        return self._a[0]

    def max(self) -> int:
        return self._a[-1]

    def ceiling(self, x: int) -> int | None:
        """Smallest element >= x."""
        i = bisect_left(self._a, x)
        return self._a[i] if i < len(self._a) else None

    def floor(self, x: int) -> int | None:
        """Largest element <= x."""
        i = bisect_right(self._a, x)
        return self._a[i - 1] if i else None


def contains_nearby_almost_duplicate(nums: list[int], index_diff: int, value_diff: int) -> bool:
    """Two indices <= index_diff apart with values <= value_diff apart. 220.

    >>> contains_nearby_almost_duplicate([1, 2, 3, 1], 3, 0)
    True
    >>> contains_nearby_almost_duplicate([1, 5, 9, 1, 5, 9], 2, 3)
    False
    """
    window = SortedMultiset()
    for i, x in enumerate(nums):
        y = window.ceiling(x - value_diff)
        if y is not None and y <= x + value_diff:  # SLOT: query
            return True
        window.add(x)
        if i >= index_diff:
            window.remove(nums[i - index_diff])
    return False


def longest_subarray(nums: list[int], limit: int) -> int:
    """Longest subarray with max - min <= limit, extremes from a multiset. 1438.

    >>> longest_subarray([8, 2, 4, 7], 4), longest_subarray([10, 1, 2, 4, 7, 2], 5)
    (2, 4)
    """
    window = SortedMultiset()
    best = left = 0
    for right, x in enumerate(nums):
        window.add(x)
        while window.max() - window.min() > limit:
            window.remove(nums[left])
            left += 1
        best = max(best, right - left + 1)
    return best


class MyCalendar:
    """Non-overlapping half-open bookings; check the two neighbours. 729, 731, 715.

    >>> c = MyCalendar()
    >>> [c.book(10, 20), c.book(15, 25), c.book(20, 30), c.book(5, 10), c.book(5, 11)]
    [True, False, True, True, False]
    """

    def __init__(self) -> None:
        self._booked: list[tuple[int, int]] = []  # sorted (start, end)

    def book(self, start: int, end: int) -> bool:
        i = bisect_left(self._booked, (start, end))
        if i > 0 and self._booked[i - 1][1] > start:  # previous ends after we start
            return False
        if i < len(self._booked) and self._booked[i][0] < end:  # next starts before we end
            return False
        self._booked.insert(i, (start, end))
        return True
