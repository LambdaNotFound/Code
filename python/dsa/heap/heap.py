"""
LeetCode heap problems: design task manager

Go's heap.go also holds a generic Heap[T] for container/heap; Python's heapq
works on plain lists, so only the task manager is translated.

translated from go/dsa/heap/heap.go
"""

import heapq

"""
3408. Design Task Manager

Users own tasks with priorities. Initialize from tasks[i] = [userId, taskId,
priority]; add(userId, taskId, priority) adds a task, edit(taskId,
newPriority) changes one, rmv(taskId) removes one, and execTop() runs and
removes the task with the highest priority, the highest taskId on a tie,
returning its userId, or -1 when no task is left.

A dict from taskId to (userId, priority) is the truth; the heap holds
(-priority, -taskId) entries, negated so heapq's min comes out as the best,
and may keep stale ones. edit pushes a fresh entry and rmv only deletes from
the dict. execTop pops until the top entry still matches the dict: lazy
invalidation by comparison, so a task edited away from a priority and back
again still runs once.

Time: O(log n) for add and edit, O(1) for rmv, O(log n) amortized for
execTop, since each entry is popped at most once
Space: O(n + e), e the edits
translated from go/dsa/heap/heap.go
"""


class TaskManager:
    def __init__(self, tasks: list[list[int]]):
        self.owners: dict[int, tuple[int, int]] = {}  # taskId → (userId, priority)
        self.queue: list[tuple[int, int]] = []  # (-priority, -taskId); may hold stale entries
        for user_id, task_id, priority in tasks:
            self.add(user_id, task_id, priority)

    def add(self, userId: int, taskId: int, priority: int) -> None:
        self.owners[taskId] = (userId, priority)
        heapq.heappush(self.queue, (-priority, -taskId))

    def edit(self, taskId: int, newPriority: int) -> None:
        self.owners[taskId] = (self.owners[taskId][0], newPriority)
        heapq.heappush(self.queue, (-newPriority, -taskId))  # the old entry goes stale

    def rmv(self, taskId: int) -> None:
        del self.owners[taskId]  # its entries go stale

    def execTop(self) -> int:
        while self.queue:
            neg_priority, neg_task = heapq.heappop(self.queue)
            owner = self.owners.get(-neg_task)
            if owner is not None and owner[1] == -neg_priority:
                del self.owners[-neg_task]
                return owner[0]
        return -1
