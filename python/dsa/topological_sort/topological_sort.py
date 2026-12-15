"""
LeetCode topological sort problems: course schedule I and II

translated from go/dsa/topological_sort/topological_sort.go
"""

from collections import deque


class Solution:
    """
    207. Course Schedule

    There are numCourses courses labelled 0 to numCourses - 1, and
    prerequisites[i] = [a, b] means course b must be taken before course a.
    Return true if you can finish all courses. Otherwise, return false.

    Kahn's algorithm: add an edge b -> a for each pair and count each
    course's unmet prerequisites (its indegree). Take any course with none
    left; each course it unlocks loses one. A course on a cycle never gets
    to zero, so every course gets taken exactly when there is no cycle.

    Time: O(V + E), V = numCourses, E = len(prerequisites)
    Space: O(V + E)
    translated from go/dsa/topological_sort/topological_sort.go
    """

    def canFinish(self, numCourses: int, prerequisites: list[list[int]]) -> bool:
        indegree = [0] * numCourses
        adj_list: list[list[int]] = [[] for _ in range(numCourses)]
        for course, prereq_course in prerequisites:
            indegree[course] += 1
            adj_list[prereq_course].append(course)

        queue = deque(i for i in range(numCourses) if indegree[i] == 0)
        taken = 0
        while queue:
            course = queue.popleft()
            taken += 1
            for next_course in adj_list[course]:
                indegree[next_course] -= 1
                if indegree[next_course] == 0:
                    queue.append(next_course)

        return taken == numCourses

    """
    210. Course Schedule II

    Same input as 207. Return an order in which to take every course, or an
    empty array if there is none. Any valid order is accepted.

    Kahn's algorithm as in 207, recording courses as they are taken: a
    course enters the queue only once all its prerequisites are taken. If a
    cycle leaves some course untaken, no order exists.

    Time: O(V + E)
        Building indegree and adj_list: O(E)
        Seeding the queue: O(V)
        BFS: each course dequeued once O(V), each edge traversed once O(E)

    Space: O(V + E)
        adj_list: O(V + E) — V sublists with E total entries
        indegree, queue, order: O(V) each
    translated from go/dsa/topological_sort/topological_sort.go
    """

    def findOrder(self, numCourses: int, prerequisites: list[list[int]]) -> list[int]:
        indegree = [0] * numCourses
        adj_list: list[list[int]] = [[] for _ in range(numCourses)]
        for course, prereq_course in prerequisites:
            indegree[course] += 1
            adj_list[prereq_course].append(course)

        queue = deque(i for i in range(numCourses) if indegree[i] == 0)
        order: list[int] = []
        while queue:
            course = queue.popleft()
            order.append(course)
            for next_course in adj_list[course]:
                indegree[next_course] -= 1
                if indegree[next_course] == 0:
                    queue.append(next_course)

        if len(order) != numCourses:
            return []
        return order
