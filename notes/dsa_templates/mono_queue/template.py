"""Monotonic deque: a queue kept sorted by popping from the back whatever a
new element makes useless, so the front is always the extreme of the current
window. Each index enters and leaves once, so a pass is O(n).

collections.deque gives O(1) pops at both ends; a list's pop(0) is O(n).
Lines marked SLOT change from problem to problem.
"""

from collections import deque
from itertools import accumulate


def max_sliding_window(nums: list[int], k: int) -> list[int]:
    """Maximum of every window of size k. 239, 1696.

    >>> max_sliding_window([1, 3, -1, -3, 5, 3, 6, 7], 3)
    [3, 3, 5, 5, 6, 7]
    >>> max_sliding_window([1], 1)
    [1]
    """
    q: deque[int] = deque()  # indices; values strictly decrease front to back
    out = []
    for i, x in enumerate(nums):
        while q and nums[q[-1]] <= x:  # SLOT: >= keeps the minimum
            q.pop()
        q.append(i)
        if q[0] <= i - k:  # front left the window
            q.popleft()
        if i >= k - 1:
            out.append(nums[q[0]])
    return out


def longest_subarray(nums: list[int], limit: int) -> int:
    """Longest subarray with max - min <= limit; two deques of values. 1438.

    >>> longest_subarray([8, 2, 4, 7], 4)
    2
    >>> longest_subarray([10, 1, 2, 4, 7, 2], 5)
    4
    >>> longest_subarray([4, 2, 2, 2, 4, 4, 2, 2], 0)
    3
    """
    max_q: deque[int] = deque()
    min_q: deque[int] = deque()
    best = left = 0
    for right, x in enumerate(nums):
        while max_q and max_q[-1] < x:
            max_q.pop()
        max_q.append(x)
        while min_q and min_q[-1] > x:
            min_q.pop()
        min_q.append(x)
        while max_q[0] - min_q[0] > limit:  # SLOT: window validity
            if max_q[0] == nums[left]:
                max_q.popleft()
            if min_q[0] == nums[left]:
                min_q.popleft()
            left += 1
        best = max(best, right - left + 1)
    return best


def shortest_subarray(nums: list[int], k: int) -> int:
    """Shortest subarray with sum >= k, negatives allowed; deque over prefix sums. 862.

    >>> shortest_subarray([1], 1), shortest_subarray([1, 2], 4)
    (1, -1)
    >>> shortest_subarray([2, -1, 2], 3), shortest_subarray([1, 1, 1, 1, 1, 10], 11)
    (3, 2)
    """
    prefix = list(accumulate(nums, initial=0))
    best = len(nums) + 1
    q: deque[int] = deque()  # indices; prefix values increase front to back
    for j, p in enumerate(prefix):
        while q and p - prefix[q[0]] >= k:
            best = min(best, j - q.popleft())
        while q and prefix[q[-1]] >= p:
            q.pop()
        q.append(j)
    return best if best <= len(nums) else -1
