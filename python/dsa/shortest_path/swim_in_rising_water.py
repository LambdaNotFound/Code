"""
LeetCode 778 swim in rising water

translated from go/dsa/shortest_path/swim_in_rising_water.go
"""

import heapq
from collections import deque


class Solution:
    """
    778. Swim in Rising Water

    grid is an n x n permutation of 0..n²-1. At time t you can swim between
    adjacent cells whose elevations are both at most t. Find the least t at
    which (n-1, n-1) can be reached from (0, 0).

    1. Binary search on t, checking each t with BFS (here) or DFS
       (swimInWaterDFS): O(n² log n) time, O(n²) space
    2. Dijkstra on the highest elevation along the path
       (swimInWaterDijkstra): O(n² log n) time, O(n²) space
    translated from go/dsa/shortest_path/swim_in_rising_water.go
    """

    def swimInWater(self, grid: list[list[int]]) -> int:
        n = len(grid)
        dirs = ((0, 1), (0, -1), (1, 0), (-1, 0))

        # check if path exists using only cells with elevation <= t;
        # t never drops below grid[0][0], where the search starts
        def can_reach(t: int) -> bool:
            visited = [[False] * n for _ in range(n)]
            visited[0][0] = True
            queue = deque([(0, 0)])
            while queue:
                row, col = queue.popleft()
                if row == n - 1 and col == n - 1:
                    return True
                for dr, dc in dirs:
                    nr, nc = row + dr, col + dc
                    if 0 <= nr < n and 0 <= nc < n and not visited[nr][nc] and grid[nr][nc] <= t:
                        visited[nr][nc] = True
                        queue.append((nr, nc))
            return False

        # binary search on answer t in [grid[0][0], n*n-1]
        lo, hi = grid[0][0], n * n - 1
        while lo < hi:
            mid = (lo + hi) // 2
            if can_reach(mid):
                hi = mid  # try smaller t
            else:
                lo = mid + 1  # need larger t
        return lo

    # Go's DFS recurses once per cell along its path, up to n² = 2,500 deep,
    # past Python's default limit of 1,000 frames, so this one keeps a stack.
    def swimInWaterDFS(self, grid: list[list[int]]) -> int:
        n = len(grid)
        dirs = ((0, 1), (1, 0), (0, -1), (-1, 0))

        def dfs(t: int) -> bool:
            visited = {(0, 0)}
            stack = [(0, 0)]
            while stack:
                row, col = stack.pop()
                if row == n - 1 and col == n - 1:
                    return True
                for dr, dc in dirs:
                    r, c = row + dr, col + dc
                    if 0 <= r < n and 0 <= c < n and (r, c) not in visited and grid[r][c] <= t:
                        visited.add((r, c))
                        stack.append((r, c))
            return False

        left, right = grid[0][0], n * n - 1
        while left < right:
            mid = (left + right) // 2
            if dfs(mid):
                right = mid
            else:
                left = mid + 1
        return left

    # Dijkstra
    def swimInWaterDijkstra(self, grid: list[list[int]]) -> int:
        n = len(grid)
        dirs = ((0, 1), (0, -1), (1, 0), (-1, 0))

        heap = [(grid[0][0], 0, 0)]  # (highest elevation so far, row, col)
        visited = [[False] * n for _ in range(n)]
        visited[0][0] = True

        while heap:
            t, row, col = heapq.heappop(heap)

            if row == n - 1 and col == n - 1:
                return t

            for dr, dc in dirs:
                nr, nc = row + dr, col + dc
                if 0 <= nr < n and 0 <= nc < n and not visited[nr][nc]:
                    visited[nr][nc] = True
                    # bottleneck = max elevation
                    heapq.heappush(heap, (max(t, grid[nr][nc]), nr, nc))
        return -1
