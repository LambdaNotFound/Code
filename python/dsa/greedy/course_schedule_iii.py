"""
LeetCode greedy problems: course schedule III

translated from go/dsa/greedy/course_schedule_iii.go
"""

import heapq


class Solution:
    """
    630. Course Schedule III

    courses[i] = [duration, lastDay]: course i takes duration days, one course
    at a time, and must be finished by lastDay. Return the most courses you
    can take.

    Greedy + max-heap

    Sort courses by their end day. Iterate through them, always taking the
    current course and pushing its duration into a max-heap. If the total
    time exceeds the current course's deadline, drop the course with the
    longest duration (top of the max-heap). The number of courses remaining
    in the heap is the maximum count. heapq is a min-heap, so it holds the
    durations negated.

    Dropping the longest course frees the most time for one lost course, and
    the total fits again at once: the dropped course is at least as long as
    the current one, so the total is back to at most what it was before, which
    met an earlier deadline.

    Time: O(n log n)
    Space: O(n) for the heap
    translated from go/dsa/greedy/course_schedule_iii.go
    """

    def scheduleCourse(self, courses: list[list[int]]) -> int:
        day, taken = 0, []  # taken: negated durations
        for duration, last_day in sorted(courses, key=lambda course: course[1]):
            heapq.heappush(taken, -duration)
            day += duration
            if day > last_day:
                day += heapq.heappop(taken)  # drop the longest course taken so far
        return len(taken)
