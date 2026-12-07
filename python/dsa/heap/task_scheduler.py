"""
LeetCode heap problems: task scheduler

translated from go/dsa/heap/task_scheduler.go
"""

import heapq
from collections import Counter, deque


class Solution:
    """
    621. Task Scheduler

    Input: tasks = ["A","A","A","B","B","B"], n = 2

    Output: 8

    Heap + Queue
    Heap to track the next highest freq task
    Queue to queue(FIFO) the tasks

    Simulate the CPU one interval at a time: run the most frequent task that
    is off cooldown, and park it in the queue until n intervals have passed.
    Running the most frequent first keeps the idle slots fewest. heapq holds
    negated counts, as a max-heap.

    Time: O(T log 26), T the intervals run, at most len(tasks) × (n + 1)
    Space: O(1), at most 26 kinds of task
    translated from go/dsa/heap/task_scheduler.go
    """

    def leastInterval(self, tasks: list[str], n: int) -> int:
        ready = [-count for count in Counter(tasks).values()]
        heapq.heapify(ready)
        cooling: deque[tuple[int, int]] = deque()  # (-count left, interval it is free again)
        elapsed = 0
        while ready or cooling:
            while cooling and cooling[0][1] <= elapsed:
                heapq.heappush(ready, cooling.popleft()[0])
            if ready:
                left = heapq.heappop(ready) + 1  # one run of it
                if left:
                    cooling.append((left, elapsed + n + 1))
            elapsed += 1
        return elapsed

    # leastIntervalClaude: the same simulation, but when nothing is off
    # cooldown it jumps straight to the next task's time instead of idling one
    # interval at a time.
    # Time: O(len(tasks) log 26)
    # Space: O(1)
    def leastIntervalClaude(self, tasks: list[str], n: int) -> int:
        ready = [-count for count in Counter(tasks).values()]
        heapq.heapify(ready)
        cooling: deque[tuple[int, int]] = deque()
        now = 0
        while ready or cooling:
            if cooling and cooling[0][1] <= now:
                heapq.heappush(ready, cooling.popleft()[0])
            if ready:
                left = heapq.heappop(ready) + 1
                now += 1
                if left:
                    cooling.append((left, now + n))
            if not ready and cooling:
                now = max(now, cooling[0][1])  # nothing to run: skip ahead
        return now
