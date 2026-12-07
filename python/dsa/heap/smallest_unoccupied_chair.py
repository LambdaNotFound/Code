"""
LeetCode heap problems: the number of the smallest unoccupied chair

translated from go/dsa/heap/smallest_unoccupied_chair.go
"""

import heapq


class Solution:
    """
    1942. The Number of the Smallest Unoccupied Chair

    Sweep arrivals in time order. One heap holds who is sitting where, by
    leaving time, to free chairs as people leave; the other holds the freed
    chairs, by number, so each arrival takes the smallest. Arrival times are
    distinct, so the target friend is found by arrival time.

    Time: O(n log n)
    Space: O(n)
    translated from go/dsa/heap/smallest_unoccupied_chair.go
    """

    def smallestChair(self, times: list[list[int]], targetFriend: int) -> int:
        target_arrival = times[targetFriend][0]
        sitting: list[tuple[int, int]] = []  # (leaving time, chair)
        free: list[int] = []
        next_chair = 0
        for arrival, leaving in sorted(times):
            while sitting and sitting[0][0] <= arrival:
                heapq.heappush(free, heapq.heappop(sitting)[1])
            if free:
                chair = heapq.heappop(free)
            else:
                chair, next_chair = next_chair, next_chair + 1
            if arrival == target_arrival:
                return chair
            heapq.heappush(sitting, (leaving, chair))
        return -1  # unreachable when targetFriend is valid
