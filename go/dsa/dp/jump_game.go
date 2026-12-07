package dp

import "math"

/**
 * 55. Jump Game
 *
 * You are given an integer array nums. You are initially positioned at the
 * array's first index, and each element represents your maximum jump length
 * at that position. Return true if you can reach the last index.
 *
 * table[i] is whether index i can be reached. Walk forward from each
 * reachable index, marking every index its jump covers, and stop at the first
 * index nothing reaches.
 *
 * Time: O(n × max jump), O(n²) at worst
 * Space: O(n)
 */
func canJump(nums []int) bool {
	table := make([]bool, len(nums))
	table[0] = true
	for i := 0; i < len(nums) && table[i]; i++ {
		for j := 1; j <= nums[i] && i+j < len(nums); j++ {
			table[i+j] = true
		}
	}
	return table[len(nums)-1]
}

// canJumpGreedy: the reachable indices always form a prefix, so the table
// collapses to its end, maxReach. Index i is reachable while i <= maxReach,
// and it stretches maxReach to i + nums[i].
// Time: O(n)
// Space: O(1)
func canJumpGreedy(nums []int) bool {
	maxReach := 0
	for i, num := range nums {
		if i > maxReach {
			return false
		}
		maxReach = max(maxReach, i+num)
	}
	return true
}

/**
 * 45. Jump Game II
 *
 * Return the minimum number of jumps to reach the last index; the test cases
 * guarantee that it can be reached.
 *
 * dp[i] is the fewest jumps that reach index i. Each index relaxes every index
 * its jump covers. Every index before the last is reachable when the last one
 * is, so dp[i] + 1 never overflows.
 *
 * Time: O(n × max jump), O(n²) at worst
 * Space: O(n)
 */
func jump(nums []int) int {
	n := len(nums)
	dp := make([]int, n)
	for i := range dp {
		dp[i] = math.MaxInt
	}
	dp[0] = 0

	for i := 0; i < n; i++ {
		for j := 1; j <= nums[i] && i+j < n; j++ {
			dp[i+j] = min(dp[i+j], dp[i]+1)
		}
	}
	return dp[n-1]
}
