"""
OtterAI mock interview: trapping rain water on a 2D height map

translated from go/interview/otterai_trap_rain_water.go
"""

import heapq


class Solution:
    """
    407. Trapping Rain Water II

    Water leaves the map only over its edge, so flood inward from the border.
    A min-heap holds the frontier, each cell with the water level it can hold,
    the lowest wall between it and the edge. The lowest frontier cell bounds
    every unvisited neighbour: the neighbour fills up to that level, or stays
    at its own height when it is taller, and joins the frontier at the higher
    of the two.

    Time: O(mn log(mn))
    Space: O(mn)
    translated from go/interview/otterai_trap_rain_water.go
    """

    def trapRainWater(self, heightMap: list[list[int]]) -> int:
        m, n = len(heightMap), len(heightMap[0])
        visited = [[False] * n for _ in range(m)]
        frontier = []  # (level, row, col)
        for i in range(m):
            for j in range(n):
                if i in (0, m - 1) or j in (0, n - 1):
                    visited[i][j] = True
                    frontier.append((heightMap[i][j], i, j))
        heapq.heapify(frontier)

        water = 0
        while frontier:
            level, row, col = heapq.heappop(frontier)
            for r, c in ((row, col + 1), (row, col - 1), (row - 1, col), (row + 1, col)):
                if 0 <= r < m and 0 <= c < n and not visited[r][c]:
                    visited[r][c] = True
                    height = heightMap[r][c]
                    water += max(0, level - height)
                    heapq.heappush(frontier, (max(level, height), r, c))
        return water
