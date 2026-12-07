package dp

/**
 * 198. House Robber
 *
 * Adjacent houses can't both be robbed. Return the most money you can rob.
 *
 * dp[i] is the most from houses 0..i: skip house i and keep dp[i-1], or rob
 * it and add dp[i-2].
 *
 * Time: O(n)
 * Space: O(n)
 */
func rob(nums []int) int {
	if len(nums) <= 1 {
		return nums[0]
	}

	dp := make([]int, len(nums))
	dp[0], dp[1] = nums[0], max(nums[0], nums[1])

	for i := 2; i < len(nums); i++ {
		dp[i] = max(dp[i-1], dp[i-2]+nums[i])
	}

	return dp[len(nums)-1]
}

/**
 * 213. House Robber II
 *
 * All houses at this place are arranged in a circle.
 *
 * The first and last houses are now adjacent, so at most one of them is
 * robbed: the answer is the better of 198 on the houses without the last and
 * 198 on the houses without the first.
 *
 * Time: O(n)
 * Space: O(n)
 */
func robII(nums []int) int {
	if len(nums) == 1 {
		return nums[0]
	}
	return max(rob(nums[:len(nums)-1]), rob(nums[1:]))
}
