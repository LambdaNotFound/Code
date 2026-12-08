package memoization

/**
 * 70. Climbing Stairs
 *
 * You climb n steps, 1 or 2 at a time. The last move starts from step n-1 or
 * from step n-2, so ways(n) = ways(n-1) + ways(n-2), with ways(0) = ways(1) = 1:
 * the Fibonacci numbers. Recursing on that directly solves the same
 * subproblems exponentially often; the memo slice solves each ways(k) once.
 * memo[k] == 0 means not solved yet, since every answer is at least 1.
 *
 * Time: O(n)
 * Space: O(n) for the memo and the call stack
 */
func climbStairs(n int) int {
	memo := make([]int, n+1)
	var ways func(steps int) int
	ways = func(steps int) int {
		if steps <= 1 {
			return 1
		}
		if memo[steps] == 0 {
			memo[steps] = ways(steps-1) + ways(steps-2)
		}
		return memo[steps]
	}
	return ways(n)
}

// climbStairsNaive recurses on the recurrence with no memo, so every branch
// that reaches ways(k) solves it again: 2·ways(n) - 1 calls in all, about
// 3.7 × 10⁹ at n = 45.
// Time: O(φⁿ), φ ≈ 1.618
// Space: O(n) for the call stack
func climbStairsNaive(n int) int {
	if n <= 1 {
		return 1
	}
	return climbStairsNaive(n-1) + climbStairsNaive(n-2)
}

// climbStairsBottomUp fills the table from the base cases up, the order the
// memo version's calls finish in, with no recursion. n >= 1, so ways[1]
// exists.
// Time: O(n)
// Space: O(n)
func climbStairsBottomUp(n int) int {
	ways := make([]int, n+1)
	ways[0], ways[1] = 1, 1
	for i := 2; i <= n; i++ {
		ways[i] = ways[i-1] + ways[i-2]
	}
	return ways[n]
}

// climbStairsTwoVars keeps only the last two table entries, all that each
// step reads.
// Time: O(n)
// Space: O(1)
func climbStairsTwoVars(n int) int {
	prev, cur := 1, 1 // ways(0), ways(1)
	for i := 2; i <= n; i++ {
		prev, cur = cur, prev+cur
	}
	return cur
}
