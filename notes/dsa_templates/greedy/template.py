"""Greedy: farthest reach, BFS levels without a queue, a running balance with
restart, interval scheduling by end time, and a heap that undoes the worst
earlier choice.

Each rests on an exchange argument: swapping any optimal solution's choice
for the greedy one never makes it worse. Lines marked SLOT change from
problem to problem.
"""

import heapq


def can_jump(nums: list[int]) -> bool:
    """Is the last index reachable? Track the farthest reach. 55.

    >>> can_jump([2, 3, 1, 1, 4]), can_jump([3, 2, 1, 0, 4])
    (True, False)
    """
    reach = 0
    for i, v in enumerate(nums):
        if i > reach:
            return False
        reach = max(reach, i + v)
    return True


def jump(nums: list[int]) -> int:
    """Fewest jumps to the last index; BFS levels without a queue. 45, 1024.

    >>> jump([2, 3, 1, 1, 4]), jump([0])
    (2, 0)
    """
    jumps = end = farthest = 0
    for i in range(len(nums) - 1):
        farthest = max(farthest, i + nums[i])
        if i == end:  # SLOT: the level boundary
            jumps += 1
            end = farthest
    return jumps


def can_complete_circuit(gas: list[int], cost: list[int]) -> int:
    """Start station for a full loop, else -1; restart after a deficit. 134.

    >>> can_complete_circuit([1, 2, 3, 4, 5], [3, 4, 5, 1, 2]), can_complete_circuit([2, 3, 4], [3, 4, 3])
    (3, -1)
    """
    total = tank = start = 0
    for i, (g, c) in enumerate(zip(gas, cost)):
        total += g - c
        tank += g - c
        if tank < 0:
            start, tank = i + 1, 0
    return start if total >= 0 else -1


def erase_overlap_intervals(intervals: list[list[int]]) -> int:
    """Fewest removals to leave no overlaps; keep the earliest end. 435, 452.

    >>> erase_overlap_intervals([[1, 2], [2, 3], [3, 4], [1, 3]]), erase_overlap_intervals([[1, 2]] * 3)
    (1, 2)
    """
    removed, end = 0, float("-inf")
    for start, stop in sorted(intervals, key=lambda iv: iv[1]):
        if start >= end:  # SLOT: > if touching intervals overlap
            end = stop
        else:
            removed += 1
    return removed


def schedule_course(courses: list[list[int]]) -> int:
    """Most [duration, deadline] courses finishable; undo the longest. 630, 871.

    heapq is a min-heap, so durations go in negated.

    >>> schedule_course([[100, 200], [200, 1300], [1000, 1250], [2000, 3200]])
    3
    """
    taken: list[int] = []  # negated durations
    time = 0
    for duration, deadline in sorted(courses, key=lambda c: c[1]):
        heapq.heappush(taken, -duration)
        time += duration
        if time > deadline:  # SLOT: when to undo, and which choice
            time += heapq.heappop(taken)  # adds a negative: drops the longest
    return len(taken)
