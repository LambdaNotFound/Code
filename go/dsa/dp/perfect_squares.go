package dp

import "math"

/**
 * 279. Perfect Squares
 * Return the least number of perfect square numbers that sum to n.
 *
 * DynamicProgramming, coin change whose coins are the squares 1, 4, 9, ...
 *     dp[i] stores the fewest squares that sum to i:
 *
 *     dp[i] = min(dp[i - k*k] + 1) over k with k*k <= i
 *         base case: dp[0] = 0
 *
 * Time: O(n√n)
 * Space: O(n)
 */
func numSquares(n int) int {
	dp := make([]int, n+1)
	for i := 1; i <= n; i++ {
		dp[i] = i // i ones always work, so it bounds the answer
		for k := 1; k*k <= i; k++ {
			dp[i] = min(dp[i], dp[i-k*k]+1)
		}
	}
	return dp[n]
}

// numSquaresWithList returns the squares themselves, not just how many.
// last[i] records the square that ends the best sum for i, so the list is
// rebuilt by walking i, i - last[i], ... down to 0.
// Time: O(n√n)
// Space: O(n)
func numSquaresWithList(n int) []int {
	dp := make([]int, n+1)
	last := make([]int, n+1)
	for i := 1; i <= n; i++ {
		dp[i] = math.MaxInt
		for k := 1; k*k <= i; k++ {
			if dp[i-k*k]+1 < dp[i] {
				dp[i], last[i] = dp[i-k*k]+1, k*k
			}
		}
	}

	squares := []int{}
	for i := n; i > 0; i -= last[i] {
		squares = append(squares, last[i])
	}
	return squares
}
