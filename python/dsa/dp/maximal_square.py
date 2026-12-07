"""
LeetCode DP problems: maximal square

translated from go/dsa/dp/maximal_square.go
"""


class Solution:
    """
    221. Maximal Square

    Given an m x n binary matrix filled with 0's and 1's, find the largest square containing only 1's and return its area.

    dp[r][c] is the side of the largest all-1 square whose bottom-right corner
    is cell (r-1, c-1): one more than the smallest of the squares ending above,
    to the left and diagonally above-left. The extra row and column of zeros
    stand in for the edges.

    Time: O(m × n)
    Space: O(m × n)
    translated from go/dsa/dp/maximal_square.go
    """

    def maximalSquare(self, matrix: list[list[str]]) -> int:
        m, n = len(matrix), len(matrix[0])
        dp = [[0] * (n + 1) for _ in range(m + 1)]
        side = 0
        for r in range(1, m + 1):
            for c in range(1, n + 1):
                if matrix[r - 1][c - 1] == "1":
                    dp[r][c] = 1 + min(dp[r - 1][c], dp[r - 1][c - 1], dp[r][c - 1])
                    side = max(side, dp[r][c])
        return side * side
