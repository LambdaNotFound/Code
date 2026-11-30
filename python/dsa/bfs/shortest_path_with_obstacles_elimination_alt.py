class Solution:
    """
    1293. Shortest Path in a Grid with Obstacles Elimination

    The same BFS, with visited as a set of states and each level as a list, so
    there is no queue to pop from. It has no early exit for a large k.

    Go's file also has shortestPathTopDown. It is not translated, because
    memoized DFS does not work here: two open cells lead to each other, so the
    recursion never ends.

    Time: O(m * n * k) Space: O(m * n * k)
    translated from go/dsa/bfs/shortest_path_with_obstacles_elimination_alt.go
    """

    def shortestPathAlt(self, grid: list[list[int]], k: int) -> int:
        m, n = len(grid), len(grid[0])
        level = [(0, 0, k)]
        visited = {(0, 0, k)}
        steps = 0

        while level:
            next_level = []
            for row, col, elim in level:
                if row == m - 1 and col == n - 1:
                    return steps
                for dr, dc in ((0, 1), (1, 0), (0, -1), (-1, 0)):
                    r, c = row + dr, col + dc
                    if not (0 <= r < m and 0 <= c < n):
                        continue
                    state = (r, c, elim - grid[r][c])  # an obstacle costs 1
                    if state[2] >= 0 and state not in visited:
                        visited.add(state)
                        next_level.append(state)
            level = next_level
            steps += 1
        return -1
