"""
LeetCode DP problems: unique paths and minimum path sum

translated from go/dsa/dp/unique_paths.go
"""

import math


class Solution:
    """
    62. Unique Paths

    The robot tries to move to the bottom-right corner (i.e., grid[m - 1][n - 1]).

    DynamicProgramming, Time: O(m x n), Space: O(m x n) => O(n)
        dp[i, j] stores the steps to reach [i, j]:

        dp[i, j] = dp[i-1][j] + dp[i][j-1]

    One row is enough: before dp[j] += dp[j-1], dp[j] still holds the cell
    above and dp[j-1] already holds the cell to the left.
    translated from go/dsa/dp/unique_paths.go
    """

    def uniquePaths(self, m: int, n: int) -> int:
        dp = [1] * n
        for _ in range(1, m):
            for j in range(1, n):
                dp[j] += dp[j - 1]
        return dp[-1]

    # uniquePaths2D: the full table, before folding it onto one row. The first
    # row and column have one path each.
    # Time: O(m × n)
    # Space: O(m × n)
    def uniquePaths2D(self, m: int, n: int) -> int:
        ways = [[1] * n for _ in range(m)]
        for r in range(1, m):
            for c in range(1, n):
                ways[r][c] = ways[r - 1][c] + ways[r][c - 1]
        return ways[-1][-1]

    """
    64. Minimum Path Sum

    Given an m x n grid filled with non-negative numbers, find a path from top
    left to bottom right which minimizes the sum of all numbers along its path.
    You can only move either down or right.

    dp[j] is the cheapest path to cell (i, j) of the current row: the cheaper
    of the cell above (dp[j] before it is overwritten) and the cell to the left
    (dp[j-1]), plus the cell itself.

    Time: O(m × n)
    Space: O(n)

    Follow-ups:
    "What if the robot can also move diagonally?" — minPathSumDiagonally below
    "What if we want max candies with K obstacles we can break?"
     - LeetCode 1293: Shortest Path in a Grid with Obstacles Elimination
    "What if the grid contains negative numbers?"
    translated from go/dsa/dp/unique_paths.go
    """

    def minPathSum(self, grid: list[list[int]]) -> int:
        n = len(grid[0])
        dp = [0] * n
        dp[0] = grid[0][0]
        for col in range(1, n):
            dp[col] = dp[col - 1] + grid[0][col]
        for row in grid[1:]:
            dp[0] += row[0]
            for j in range(1, n):
                dp[j] = min(dp[j - 1], dp[j]) + row[j]
        return dp[-1]

    # minPathSumNaive: plain recursion from the top left, trying right and down
    # at every cell. It walks every path, C(m+n-2, m-1) of them, so it is
    # exponential: for comparison only. It nests at most m + n calls deep.
    # Time: O(2^(m+n))
    # Space: O(m + n) for the recursion
    def minPathSumNaive(self, grid: list[list[int]]) -> int:
        m, n = len(grid), len(grid[0])

        def dfs(r: int, c: int) -> float:
            if r == m or c == n:
                return math.inf
            if r == m - 1 and c == n - 1:
                return grid[r][c]
            return grid[r][c] + min(dfs(r, c + 1), dfs(r + 1, c))

        return int(dfs(0, 0))

    # minPathSumBottomUp: the same table, kept in the grid itself, so it needs
    # no extra space but overwrites the caller's grid with path sums.
    # Time: O(m × n)
    # Space: O(1)
    def minPathSumBottomUp(self, grid: list[list[int]]) -> int:
        m, n = len(grid), len(grid[0])
        for i in range(m):
            for j in range(n):
                if i == 0 and j == 0:
                    continue
                if i == 0:
                    grid[i][j] += grid[i][j - 1]
                elif j == 0:
                    grid[i][j] += grid[i - 1][j]
                else:
                    grid[i][j] += min(grid[i - 1][j], grid[i][j - 1])
        return grid[-1][-1]

    # minPathSumDiagonally: the follow-up where the robot may also step
    # diagonally down and right, so it is not an answer to 64. The cell up and
    # to the left is the row above's dp[j-1], saved before the left cell
    # overwrites it.
    # Time: O(m × n)
    # Space: O(n)
    def minPathSumDiagonally(self, grid: list[list[int]]) -> int:
        n = len(grid[0])
        dp = [0] * n
        dp[0] = grid[0][0]
        for col in range(1, n):
            dp[col] = dp[col - 1] + grid[0][col]
        for row in grid[1:]:
            prev_diag = dp[0]
            dp[0] += row[0]
            for j in range(1, n):
                # dp[j] is still the row above; save it as the next diagonal
                prev_diag, dp[j] = dp[j], min(dp[j], dp[j - 1], prev_diag) + row[j]
        return dp[-1]
