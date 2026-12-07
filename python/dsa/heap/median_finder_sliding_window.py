"""
LeetCode heap problems: sliding window median

translated from go/dsa/heap/median_finder_sliding_window.go
"""

import heapq
from bisect import bisect_left, insort
from collections import Counter


class Solution:
    """
    480. Sliding Window Median

    Two Heaps + Lazy Deletion for Sliding Window Median

    low, a max-heap of negated values, holds the lower half of the window and
    high the upper half, with low one larger when k is odd, so the median sits
    on the tops. The value leaving the window is only counted as deleted for
    the half that owns it, and dropped once it reaches a top; low_size and
    high_size count the live values, which is what the balance needs.

    Time: O(n log n)
    Space: O(n), since deleted values linger until they surface
    translated from go/dsa/heap/median_finder_sliding_window.go
    """

    def medianSlidingWindow(self, nums: list[int], k: int) -> list[float]:
        low: list[int] = []  # negated
        high: list[int] = []
        gone_low: Counter = Counter()  # values deleted from low, by value
        gone_high: Counter = Counter()
        sizes = {"low": 0, "high": 0}

        def purge(heap: list[int], gone: Counter, sign: int) -> None:
            while heap and gone[sign * heap[0]]:
                gone[sign * heap[0]] -= 1
                heapq.heappop(heap)

        def rebalance() -> None:
            if sizes["low"] > sizes["high"] + 1:
                purge(low, gone_low, -1)
                heapq.heappush(high, -heapq.heappop(low))
                sizes["low"] -= 1
                sizes["high"] += 1
            elif sizes["high"] > sizes["low"]:
                purge(high, gone_high, 1)
                heapq.heappush(low, -heapq.heappop(high))
                sizes["high"] -= 1
                sizes["low"] += 1

        def add(value: int) -> None:
            purge(low, gone_low, -1)
            if not low or value <= -low[0]:
                heapq.heappush(low, -value)
                sizes["low"] += 1
            else:
                heapq.heappush(high, value)
                sizes["high"] += 1
            rebalance()

        def remove(value: int) -> None:
            purge(low, gone_low, -1)
            if value <= -low[0]:  # the lower half owns it
                gone_low[value] += 1
                sizes["low"] -= 1
            else:
                gone_high[value] += 1
                sizes["high"] -= 1
            rebalance()

        def median() -> float:
            purge(low, gone_low, -1)
            purge(high, gone_high, 1)
            if k % 2:
                return float(-low[0])
            return (-low[0] + high[0]) / 2

        for value in nums[:k]:
            add(value)
        result = [median()]
        for i in range(k, len(nums)):
            add(nums[i])
            remove(nums[i - k])
            result.append(median())
        return result

    # medianSlidingWindowInsertion: naive. Keep the window sorted: insort adds
    # each new value and bisect_left finds the old one to delete.
    # Time: O(n × k)
    # Space: O(k)
    def medianSlidingWindowInsertion(self, nums: list[int], k: int) -> list[float]:
        window = sorted(nums[:k])

        def median() -> float:
            if k % 2:
                return float(window[k // 2])
            return (window[k // 2 - 1] + window[k // 2]) / 2

        result = [median()]
        for i in range(k, len(nums)):
            insort(window, nums[i])
            del window[bisect_left(window, nums[i - k])]
            result.append(median())
        return result
