"""
LeetCode monotonic queue problems: sliding window maximum, longest subarray
within a limit

A monotonic queue keeps a window's candidates in sorted order of value.
Decreasing from front to back: before pushing x, pop every value smaller than
x off the back. None of them can be the max while x is in the window, so the
front is the window's max. Increasing mirrors it for the min. Each element is
pushed and popped at most once, so a whole pass is O(n).

translated from go/dsa/mono_queue/mono_queue.go
"""

from collections import deque


class Solution:
    """
    239. Sliding Window Maximum

    Keep a decreasing queue of indices: drop the front once it leaves the
    window, pop smaller values off the back, push i, and once the first window
    is full the front is its max. It holds indices, not values, so the front
    can be checked against the window's left edge.

    Time: O(n)
    Space: O(k) for the queue, besides the output
    translated from go/dsa/mono_queue/mono_queue.go
    """

    def maxSlidingWindow(self, nums: list[int], k: int) -> list[int]:
        window: deque[int] = deque()  # indices, their values decreasing from front to back
        result = []
        for i, num in enumerate(nums):
            if window and window[0] <= i - k:
                window.popleft()  # the front left the window; one index leaves per step
            while window and nums[window[-1]] < num:
                window.pop()
            window.append(i)
            if i >= k - 1:  # the first window is full
                result.append(nums[window[0]])
        return result

    """
    1438. Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit

    Slide a window [left, right] with two monotonic queues of its values:
    max_deque decreasing, so max_deque[0] is the window's max, and min_deque
    increasing, so min_deque[0] is its min. After adding nums[right], move left
    up until max - min <= limit. The queues hold values, not indices, so the
    pops use strict < and >, and equal values all stay: when nums[left] leaves
    and equals a front, that front is its own entry, the oldest in the window.
    Two heaps or a sorted multiset of the window also work, in O(n log n).

    Time: O(n)
    Space: O(n) for the queues
    translated from go/dsa/mono_queue/mono_queue.go
    """

    def longestSubarray(self, nums: list[int], limit: int) -> int:
        max_deque: deque[int] = deque()  # monotonic decreasing — front is max
        min_deque: deque[int] = deque()  # monotonic increasing — front is min
        result = 0

        left = 0
        for right, num in enumerate(nums):
            # maintain monotonic decreasing max deque
            while max_deque and max_deque[-1] < num:
                max_deque.pop()
            max_deque.append(num)

            # maintain monotonic increasing min deque
            while min_deque and min_deque[-1] > num:
                min_deque.pop()
            min_deque.append(num)

            # shrink window until constraint is satisfied
            while max_deque[0] - min_deque[0] > limit:
                evicted = nums[left]
                left += 1
                if evicted == max_deque[0]:
                    max_deque.popleft()
                if evicted == min_deque[0]:
                    min_deque.popleft()

            result = max(result, right - left + 1)

        return result

    # longestSubarrayNaive tries every start and extends the end, tracking the
    # subarray's min and max as it grows.
    # Time: O(n²)
    # Space: O(1)
    def longestSubarrayNaive(self, nums: list[int], limit: int) -> int:
        best = 1
        for i, first in enumerate(nums):
            low = high = first
            for j in range(i + 1, len(nums)):
                low, high = min(low, nums[j]), max(high, nums[j])
                if high - low <= limit:
                    best = max(best, j - i + 1)
        return best
