from collections import deque


class Solution:
    """
    1293. Shortest Path in a Grid with Obstacles Elimination

    BFS state (row, col, eliminations remaining)

    The same cell with a different number of eliminations left is a different
    state, so visited is 3D: visited[row][col][elim]. Stepping onto an obstacle
    costs one elimination, and grid[r][c] is exactly that cost (0 or 1).

    Time: O(m * n * k) Space: O(m * n * k)
    translated from go/dsa/bfs/shortest_path_with_obstacles_elimination.go
    """

    def shortestPath(self, grid: list[list[int]], k: int) -> int:
        m, n = len(grid), len(grid[0])

        # optimization: k is enough to clear every obstacle on a shortest path
        if k >= m + n - 2:
            return m + n - 2

        visited = [[[False] * (k + 1) for _ in range(n)] for _ in range(m)]
        visited[0][0][k] = True
        queue = deque([(0, 0, k)])
        steps = 0

        while queue:
            steps += 1
            for _ in range(len(queue)):
                row, col, elim = queue.popleft()
                for dr, dc in ((1, 0), (0, 1), (-1, 0), (0, -1)):
                    r, c = row + dr, col + dc
                    if not (0 <= r < m and 0 <= c < n):
                        continue
                    if r == m - 1 and c == n - 1:
                        return steps

                    next_elim = elim - grid[r][c]
                    # check the sign first: index -1 would read the last entry
                    if next_elim < 0 or visited[r][c][next_elim]:
                        continue
                    visited[r][c][next_elim] = True
                    queue.append((r, c, next_elim))
        return -1
