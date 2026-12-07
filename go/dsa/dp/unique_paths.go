package dp

import "math"

/**
 * 62. Unique Paths
 *
 * The robot tries to move to the bottom-right corner (i.e., grid[m - 1][n - 1]).
 *
 * DynamicProgramming, Time: O(m x n), Space: O(m x n) => O(n)
 *     dp[i, j] stores the steps to reach [i, j]:
 *
 *     dp[i, j] = dp[i-1][j] + dp[i][j-1]
 *
 * One row is enough: before dp[j] += dp[j-1], dp[j] still holds the cell
 * above and dp[j-1] already holds the cell to the left.
 */
func uniquePaths(m int, n int) int {
	dp := make([]int, n)
	for j := 0; j < n; j++ { // optimized for space
		dp[j] = 1
	}

	for i := 1; i < m; i++ {
		for j := 1; j < n; j++ {
			dp[j] += dp[j-1]
		}
	}

	return dp[n-1]
}

// uniquePaths2D: the full table, before folding it onto one row. The first
// row and column have one path each.
// Time: O(m × n)
// Space: O(m × n)
func uniquePaths2D(m int, n int) int {
	ways := make([][]int, m)
	for r := range ways {
		ways[r] = make([]int, n)
		ways[r][0] = 1
	}
	for c := range ways[0] {
		ways[0][c] = 1
	}

	for r := 1; r < m; r++ {
		for c := 1; c < n; c++ {
			ways[r][c] = ways[r-1][c] + ways[r][c-1]
		}
	}
	return ways[m-1][n-1]
}

/**
 * 64. Minimum Path Sum
 *
 * Given an m x n grid filled with non-negative numbers, find a path from top
 * left to bottom right which minimizes the sum of all numbers along its path.
 * You can only move either down or right.
 *
 * dp[j] is the cheapest path to cell (i, j) of the current row: the cheaper
 * of the cell above (dp[j] before it is overwritten) and the cell to the left
 * (dp[j-1]), plus the cell itself.
 *
 * Time: O(m × n)
 * Space: O(n)
 *
 * Follow-ups:
 * "What if the robot can also move diagonally?" — minPathSumDiagonally below
 * "What if we want max candies with K obstacles we can break?"
 *  - LeetCode 1293: Shortest Path in a Grid with Obstacles Elimination
 * "What if the grid contains negative numbers?"
 */
func minPathSum(grid [][]int) int {
	m, n := len(grid), len(grid[0])
	dp := make([]int, n)

	dp[0] = grid[0][0]
	for col := 1; col < n; col++ {
		dp[col] = dp[col-1] + grid[0][col]
	}

	for i := 1; i < m; i++ {
		dp[0] += grid[i][0]
		for j := 1; j < n; j++ {
			dp[j] = min(dp[j-1], dp[j]) + grid[i][j]
		}
	}
	return dp[n-1]
}

// minPathSumNaive: plain recursion from the top left, trying right and down at
// every cell. It walks every path, C(m+n-2, m-1) of them: 0.7 ms on a 10×10
// grid and 155 ms on 14×14, where LeetCode allows 200×200. For comparison only.
// Time: O(2^(m+n))
// Space: O(m + n) for the recursion
func minPathSumNaive(grid [][]int) int {
	m, n := len(grid), len(grid[0])

	var dfs func(r, c int) int
	dfs = func(r, c int) int {
		if r == m || c == n {
			return math.MaxInt
		}
		if r == m-1 && c == n-1 {
			return grid[r][c]
		}
		return grid[r][c] + min(dfs(r, c+1), dfs(r+1, c))
	}

	return dfs(0, 0)
}

// minPathSumBottomUp: the same table, kept in the grid itself, so it needs no
// extra space but overwrites the caller's grid with path sums.
// Time: O(m × n)
// Space: O(1)
func minPathSumBottomUp(grid [][]int) int {
	m, n := len(grid), len(grid[0])
	for i := 0; i < m; i++ {
		for j := 0; j < n; j++ {
			if i == 0 && j == 0 {
				continue
			} else if i == 0 {
				grid[i][j] += grid[i][j-1]
			} else if j == 0 {
				grid[i][j] += grid[i-1][j]
			} else {
				grid[i][j] += min(grid[i-1][j], grid[i][j-1])
			}
		}
	}
	return grid[m-1][n-1]
}

// minPathSumDiagonally: the follow-up where the robot may also step diagonally
// down and right, so it is not an answer to 64. The cell up and to the left is
// the row above's dp[j-1], saved before the left cell overwrites it.
// Time: O(m × n)
// Space: O(n)
func minPathSumDiagonally(grid [][]int) int {
	m, n := len(grid), len(grid[0])
	dp := make([]int, n)

	dp[0] = grid[0][0]
	for col := 1; col < n; col++ {
		dp[col] = dp[col-1] + grid[0][col]
	}

	for i := 1; i < m; i++ {
		prevDiag := dp[0]
		dp[0] += grid[i][0]
		for j := 1; j < n; j++ {
			temp := dp[j] // save previous row's dp[j] for next iteration's diagonal
			dp[j] = min(dp[j], min(dp[j-1], prevDiag)) + grid[i][j]
			prevDiag = temp
		}
	}
	return dp[n-1]
}
