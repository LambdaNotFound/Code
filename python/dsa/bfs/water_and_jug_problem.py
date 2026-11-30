from collections import deque


class Solution:
    """
    365. Water and Jug Problem

    BFS over (water in jug 1, water in jug 2). After any move at least one jug
    is empty or full, so only O(x + y) states are reachable, not O(x * y).

    Time: O(x + y) Space: O(x + y)
    translated from go/dsa/bfs/water_and_jug_problem.go
    """

    def canMeasureWater(self, x: int, y: int, target: int) -> bool:
        queue = deque([(0, 0)])
        visited = {(0, 0)}

        while queue:
            a, b = queue.popleft()
            if target in (a, b, a + b):
                return True

            pour_1_to_2 = min(a, y - b)
            pour_2_to_1 = min(b, x - a)
            for state in (
                (x, b),  # fill jug 1
                (a, y),  # fill jug 2
                (0, b),  # empty jug 1
                (a, 0),  # empty jug 2
                (a - pour_1_to_2, b + pour_1_to_2),  # pour jug 1 → jug 2
                (a + pour_2_to_1, b - pour_2_to_1),  # pour jug 2 → jug 1
            ):
                if state not in visited:
                    visited.add(state)
                    queue.append(state)
        return False
