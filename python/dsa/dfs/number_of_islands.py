"""
LeetCode DFS problems: number of islands and island perimeter

translated from go/dsa/dfs/number_of_islands.go
"""

from collections import deque


class Solution:
    """
    200. Number of Islands

    - Given an m x n 2D binary grid grid which represents a map of '1's (land) and '0's (water),
    - return the number of islands.

    Each version visits every land cell once and counts one island per
    connected group. A grid can be one island of 300 × 300 = 90,000 cells,
    far past Python's default recursion limit, so the DFS keeps its own stack.
    DFS: Time: O(m × n), Space: O(m × n)
    BFS: Time: O(m × n), Space: O(m × n)
    UF:  Time: O(m × n × log(m × n)), Space: O(m × n)
    translated from go/dsa/dfs/number_of_islands.go
    """

    def numIslandsDFS(self, grid: list[list[str]]) -> int:
        m, n = len(grid), len(grid[0])
        islands = 0
        for i in range(m):
            for j in range(n):
                if grid[i][j] != "1":
                    continue
                islands += 1
                grid[i][j] = "X"  # sink the island as it is found
                stack = [(i, j)]
                while stack:
                    row, col = stack.pop()
                    for r, c in ((row + 1, col), (row, col + 1), (row - 1, col), (row, col - 1)):
                        if 0 <= r < m and 0 <= c < n and grid[r][c] == "1":
                            grid[r][c] = "X"
                            stack.append((r, c))
        return islands

    # numIslandsBFS: the same, with a queue in place of the stack.
    # Time: O(m × n)
    # Space: O(min(m, n)) on an all-land grid; O(m × n) in the worst case,
    # because an island that branches like a tree puts many cells at the same
    # distance from the start
    def numIslandsBFS(self, grid: list[list[str]]) -> int:
        m, n = len(grid), len(grid[0])
        islands = 0
        for i in range(m):
            for j in range(n):
                if grid[i][j] != "1":
                    continue
                islands += 1
                grid[i][j] = "X"
                queue = deque([(i, j)])
                while queue:
                    row, col = queue.popleft()
                    for r, c in ((row + 1, col), (row, col + 1), (row - 1, col), (row, col - 1)):
                        if 0 <= r < m and 0 <= c < n and grid[r][c] == "1":
                            grid[r][c] = "X"
                            queue.append((r, c))
        return islands

    # numIslandsUF: union-find over the cells. Every land cell starts as its own
    # island, and each union that joins two different sets removes one. Go's
    # find recurses; this one halves the path in a loop, which needs no
    # recursion and keeps the same bound.
    # Time: O(m × n × log(m × n)) without union by rank
    # Space: O(m × n)
    def numIslandsUF(self, grid: list[list[str]]) -> int:
        m, n = len(grid), len(grid[0])
        parent = list(range(m * n))

        def find(x: int) -> int:
            while parent[x] != x:
                parent[x] = parent[parent[x]]  # path halving
                x = parent[x]
            return x

        count = 0
        for i in range(m):
            for j in range(n):
                if grid[i][j] != "1":
                    continue
                count += 1
                for r, c in ((i + 1, j), (i, j + 1)):  # down and right: each edge once
                    if r < m and c < n and grid[r][c] == "1":
                        root_a, root_b = find(i * n + j), find(r * n + c)
                        if root_a != root_b:
                            parent[root_b] = root_a
                            count -= 1
        return count

    """
    463. Island Perimeter

    The grid holds exactly one island, with no lakes. DFS from its first cell:
    every step off the grid or into water crosses one edge of the perimeter.

    Time: O(m × n)
    Space: O(m × n) for the stack
    translated from go/dsa/dfs/number_of_islands.go
    """

    def islandPerimeter(self, grid: list[list[int]]) -> int:
        rows, cols = len(grid), len(grid[0])
        start = next(((r, c) for r in range(rows) for c in range(cols) if grid[r][c] == 1), None)
        if start is None:
            return 0

        visited = {start}
        stack = [start]
        perimeter = 0
        while stack:
            row, col = stack.pop()
            for r, c in ((row + 1, col), (row, col + 1), (row - 1, col), (row, col - 1)):
                if not (0 <= r < rows and 0 <= c < cols) or grid[r][c] == 0:
                    perimeter += 1  # this side faces the edge of the grid or water
                elif (r, c) not in visited:
                    visited.add((r, c))
                    stack.append((r, c))
        return perimeter

    # islandPerimeterClaude: count instead of walking — each land cell adds one
    # for every side that faces water or the edge of the grid.
    # Time: O(m × n)
    # Space: O(1)
    def islandPerimeterClaude(self, grid: list[list[int]]) -> int:
        rows, cols = len(grid), len(grid[0])
        return sum(
            1
            for row in range(rows)
            for col in range(cols)
            if grid[row][col] == 1
            for r, c in ((row + 1, col), (row, col + 1), (row - 1, col), (row, col - 1))
            if not (0 <= r < rows and 0 <= c < cols) or grid[r][c] == 0
        )
