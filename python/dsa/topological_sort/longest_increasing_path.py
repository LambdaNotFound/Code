"""
LeetCode 329. Longest Increasing Path in a Matrix, by Kahn's algorithm and
by DFS with a memo

translated from go/dsa/topological_sort/longest_increasing_path.go
"""

from collections import deque


class Solution:
    """
    329. Longest Increasing Path in a Matrix

    Return the length of the longest strictly increasing path in matrix,
    moving up, down, left or right.

    1. BFS w/ in-degrees (Kahn’s algo)
    2. DFS + memo: dp[curr] = max(dp[curr], dp[neighbor] + 1)

    Point every cell at its larger neighbours, which gives a DAG, and peel
    it with Kahn's algorithm, one BFS layer at a time from the cells with
    no smaller neighbour. A cell enters the queue only after every smaller
    neighbour has left it, so the number of layers is the number of cells
    on the longest path.

    Time: O(m·n)
    Space: O(m·n)
    translated from go/dsa/topological_sort/longest_increasing_path.go
    """

    def longestIncreasingPath(self, matrix: list[list[int]]) -> int:
        m, n = len(matrix), len(matrix[0])
        dirs = ((1, 0), (0, 1), (-1, 0), (0, -1))
        indegree = [[0] * n for _ in range(m)]
        for r in range(m):
            for c in range(n):
                for dr, dc in dirs:
                    row, col = r + dr, c + dc
                    if 0 <= row < m and 0 <= col < n and matrix[row][col] > matrix[r][c]:
                        indegree[row][col] += 1

        queue = deque((r, c) for r in range(m) for c in range(n) if indegree[r][c] == 0)
        level = 0
        while queue:
            for _ in range(len(queue)):
                r, c = queue.popleft()
                for dr, dc in dirs:
                    row, col = r + dr, c + dc
                    if 0 <= row < m and 0 <= col < n and matrix[row][col] > matrix[r][c]:
                        indegree[row][col] -= 1
                        if indegree[row][col] == 0:
                            queue.append((row, col))
            level += 1

        return level

    # longestIncreasingPathMemoization: dfs(cell) is 1 plus the longest path
    # from any larger neighbour, memoized so each cell is solved once. The
    # recursion can be as deep as the longest path: m·n = 40,000 calls when
    # the path runs in the order dfs tries neighbours. Python's default
    # recursion limit stops it near 1000, so submit longestIncreasingPath.
    #
    # Time: O(m·n)
    # Space: O(m·n)
    def longestIncreasingPathMemoization(self, matrix: list[list[int]]) -> int:
        m, n = len(matrix), len(matrix[0])
        memo = [[0] * n for _ in range(m)]
        dirs = ((0, 1), (1, 0), (0, -1), (-1, 0))

        def dfs(row: int, col: int) -> int:
            if memo[row][col] != 0:
                return memo[row][col]
            max_len = 1
            for dr, dc in dirs:
                next_row, next_col = row + dr, col + dc
                if (0 <= next_row < m and 0 <= next_col < n
                        and matrix[next_row][next_col] > matrix[row][col]):
                    max_len = max(max_len, 1 + dfs(next_row, next_col))
            memo[row][col] = max_len
            return max_len

        return max(dfs(i, j) for i in range(m) for j in range(n))
