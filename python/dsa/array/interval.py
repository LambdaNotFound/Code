import heapq
from collections import Counter
from itertools import accumulate, pairwise
from typing import List

"""
Sort by a computed value:

data.sort(key=lambda a: (a[0], -a[1], a[0] + a[1] + a[2]))
                           │      │         └─ tie on a[1] → sum all three, asc
                           │      └─ tie on a[0] → a[1] descending
                           └─ primary: a[0] ascending
"""


class Solution:
    """
    56. Merge Intervals
    """

    def merge(self, intervals: List[List[int]]) -> List[List[int]]:
        intervals.sort(key=lambda i: i[0])

        merged = [intervals[0]]
        for curr in range(1, len(intervals)):
            if merged[-1][1] >= intervals[curr][0]:  # overlapping intervals
                merged[-1] = [
                    min(merged[-1][0], intervals[curr][0]),
                    max(merged[-1][1], intervals[curr][1]),
                ]
            else:
                merged.append(intervals[curr])
        return merged

    """
    57. Insert Interval
    """

    def insert(
        self, intervals: List[List[int]], newInterval: List[int]
    ) -> List[List[int]]:
        before, after = [], []
        for curr in range(len(intervals)):
            if intervals[curr][1] < newInterval[0]:
                before.append(intervals[curr])
            elif newInterval[1] < intervals[curr][0]:
                after.append(intervals[curr])
            else:  # overlapping intervals
                newInterval = [
                    min(newInterval[0], intervals[curr][0]),
                    max(newInterval[1], intervals[curr][1]),
                ]

        return before + [newInterval] + after

    """
    435. Non-overlapping Intervals
    """

    def eraseOverlapIntervals(self, intervals: List[List[int]]) -> int:
        intervals.sort(key=lambda i: i[0])
        removed, prev = 0, 0
        for curr in range(1, len(intervals)):
            if intervals[prev][1] <= intervals[curr][0]:
                prev = curr
            else:  # overlapping intervals
                removed += 1
                if intervals[curr][1] < intervals[prev][1]:
                    prev = curr

        return removed

    # Sort-by-end alternative: keeping the interval that ends first always
    # leaves the most room for the rest, so after sorting by end, every
    # interval that starts before the last kept end is removed.
    # translated from go/dsa/array/interval.go
    def eraseOverlapIntervalsSortByEndTime(self, intervals: List[List[int]]) -> int:
        intervals.sort(key=lambda i: i[1])
        removed, prev_end = 0, float("-inf")
        for start, end in intervals:
            if start < prev_end:  # overlaps the last kept interval
                removed += 1
            else:
                prev_end = end
        return removed

    """
    986. Interval List Intersections
    """

    def intervalIntersection(
        self, firstList: List[List[int]], secondList: List[List[int]]
    ) -> List[List[int]]:
        result: List[List[int]] = []
        i, j = 0, 0
        while i < len(firstList) and j < len(secondList):
            first, second = firstList[i], secondList[j]
            if first[1] < second[0]:
                i += 1
            elif first[0] > second[1]:
                j += 1
            else:  # overlapping intervals
                intersection = [max(first[0], second[0]), min(first[1], second[1])]
                result.append(intersection)

                if first[1] < second[1]:
                    i += 1
                else:
                    j += 1
        return result

    """
    252. Meeting Rooms

    Check if there's overlap: after sorting by start, a meeting that starts
    before the previous one ends is a conflict.
    Time: O(n log n), Space: O(1) beyond the sort
    translated from go/dsa/array/interval.go
    """

    def canAttendMeetings(self, intervals: List[List[int]]) -> bool:
        intervals.sort()
        return all(prev[1] <= curr[0] for prev, curr in pairwise(intervals))

    """
    253. Meeting Rooms II

    Find the minimum number of rooms required to schedule all meetings without any conflicts.

    Two pointers: sort starts and ends separately; a start before the earliest
    unfinished end needs a new room, otherwise it takes over the room that end frees.
    Time: O(n log n), Space: O(n)
    translated from go/dsa/array/interval.go
    """

    def minMeetingRooms(self, intervals: List[List[int]]) -> int:
        starts = sorted(start for start, _ in intervals)
        ends = sorted(end for _, end in intervals)
        rooms = end_ptr = 0
        for start in starts:
            if start < ends[end_ptr]:
                rooms += 1
            else:  # a room frees up: reuse it
                end_ptr += 1
        return rooms

    # Sweep line: +1 at each start, -1 at each end, and the peak of the running
    # sum is the answer. An end and a start at the same time cancel in one key,
    # so back-to-back meetings share a room.
    def minMeetingRoomsSweepLine(self, intervals: List[List[int]]) -> int:
        timeline: Counter[int] = Counter()
        for start, end in intervals:
            timeline[start] += 1
            timeline[end] -= 1
        return max(accumulate(timeline[t] for t in sorted(timeline)), default=0)

    # Min-heap: process meetings by start time; the heap holds the end time of
    # every room in use. heapreplace pops the earliest end and pushes the new
    # one in a single sift when that room is free.
    def minMeetingRoomsMinHeap(self, intervals: List[List[int]]) -> int:
        ends: List[int] = []
        for start, end in sorted(intervals):
            if ends and ends[0] <= start:  # earliest-ending room is free: reuse it
                heapq.heapreplace(ends, end)
            else:
                heapq.heappush(ends, end)
        return len(ends)

    """
    1094. Car Pooling

    Each trip is a board event at `from` and an off-board event at `to`. Tuples
    sort by position and then by delta, so at the same stop the negative
    (off-board) delta comes first: passengers leave before new ones board.
    Time: O(n log n), Space: O(n)
    translated from go/dsa/array/interval.go
    """

    def carPooling(self, trips: List[List[int]], capacity: int) -> bool:
        events = []
        for passengers, start, end in trips:
            events.append((start, passengers))  # board
            events.append((end, -passengers))   # off-board

        load = 0
        for _, delta in sorted(events):
            load += delta
            if load > capacity:
                return False
        return True

    # Difference array alternative: the constraints bound every stop to
    # 0 <= from < to <= 1000, so index the stops directly instead of sorting.
    # O(n + 1001) time. diff[s] is the net change at stop s and its running
    # sum is the load; drop-offs and pickups at one stop cancel inside diff[s].
    def carPoolingDifferenceArray(self, trips: List[List[int]], capacity: int) -> bool:
        diff = [0] * 1001
        for passengers, start, end in trips:
            diff[start] += passengers
            diff[end] -= passengers
        return all(load <= capacity for load in accumulate(diff))

    """
    759. Employee Free Time

    Find the common free time for all employees from schedule. Each employee's
    schedule is a list of non-overlapping intervals sorted by start time.
    Return the finite, non-zero length intervals where all employees are free, sorted.

    Input: schedule = [[[2,4],[7,10]],[[1,5]],[[6,9]]]
    Output: [[5,6]]

    Flatten, sort by start, and walk the intervals keeping the furthest end so
    far: any start past it opens a gap. This is merge-then-gaps in one pass,
    and unlike the Go version it leaves schedule unmodified.
    Time: O(n log n), Space: O(n)
    translated from go/dsa/array/interval.go
    """

    def employeeFreeTime(self, schedule: List[List[List[int]]]) -> List[List[int]]:
        intervals = sorted(
            (interval for employee in schedule for interval in employee),
            key=lambda interval: interval[0],
        )

        free = []
        prev_end = intervals[0][1]
        for start, end in intervals[1:]:
            if prev_end < start:  # nobody is busy between prev_end and start
                free.append([prev_end, start])
            prev_end = max(prev_end, end)
        return free

    # K-way merge alternative: each employee's list is already sorted, so
    # heapq.merge yields every interval in start order in O(n log k) for k
    # employees, lazily, without the full sort. It keeps one cursor per
    # employee in a heap, the same thing the Go version builds by hand.
    def employeeFreeTimeHeap(self, schedule: List[List[List[int]]]) -> List[List[int]]:
        intervals = heapq.merge(*schedule, key=lambda interval: interval[0])

        free = []
        _, prev_end = next(intervals)
        for start, end in intervals:
            if prev_end < start:
                free.append([prev_end, start])
            prev_end = max(prev_end, end)
        return free

    """
    1229. Meeting Scheduler

    Given the availability time slots arrays slots1 and slots2 of two people and a meeting duration,
    return the earliest time slot that works for both of them and is of duration length.
    If there is no common time slot that satisfies the requirements, return an empty array.

    Two-pointer sweep over both sorted lists: the overlap of the two current
    slots is [max(starts), min(ends)]. Advance the slot that ends earlier; it
    cannot overlap anything the other pointer has not reached yet.
    Time: O(n log n + m log m), Space: O(1) beyond the sorts
    translated from go/dsa/array/interval.go
    """

    def minAvailableDuration(
        self, slots1: List[List[int]], slots2: List[List[int]], duration: int
    ) -> List[int]:
        slots1.sort()
        slots2.sort()
        i = j = 0
        while i < len(slots1) and j < len(slots2):
            start = max(slots1[i][0], slots2[j][0])
            end = min(slots1[i][1], slots2[j][1])
            if end - start >= duration:
                return [start, start + duration]

            if slots1[i][1] < slots2[j][1]:
                i += 1
            else:
                j += 1
        return []
