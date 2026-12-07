package dp

/**
 * 0/1 Knapsack, Unbounded Knapsack
 *
 * Loop Direction	Behavior
 * Forward (i++)	Reuses numbers (like "unlimited" items, a.k.a. unbounded knapsack)
 * Backward (i--)	Uses each number once, which is what we want for 0/1 knapsack
 *
 */

/**
 * 53. Maximum Subarray
 *
 * Given an integer array nums, find the subarray with the largest sum, and return its sum.
 *
 * Kadane's algorithm
 *
 * DynamicProgramming, Time: O(n), Space: O(1)
 *     dp[i] stores the maximum subarray ending at i
 *     dp[i] = max(nums[i],    ← start fresh at current element
 *             dp[i-1]+nums[i] ← extend previous subarray)
 */
func maxSubArray(nums []int) int {
	res := nums[0]
	prev := nums[0]
	for _, num := range nums[1:] {
		prev = max(num, prev+num)
		res = max(res, prev)
	}
	return res
}

// maxSubArrayAlt: Kadane's with the whole dp array kept instead of the
// previous entry only.
// Time: O(n)
// Space: O(n)
func maxSubArrayAlt(nums []int) int {
	n := len(nums)
	dp := make([]int, n)
	dp[0] = nums[0]
	res := dp[0]

	for i := 1; i < n; i++ {
		dp[i] = max(nums[i], dp[i-1]+nums[i])
		res = max(res, dp[i])
	}

	return res
}

/**
 * 152. Maximum Product Subarray
 *
 * DynamicProgramming, Time: O(n), Space: O(1)
 *     max[i] stores the maximum product subarray ending at i
 *     max[i] = preMax[i - 1] * nums[i] OR
 *              preMin[i - 1] * nums[i] OR
 *              nums[i]
 */
func maxProduct(nums []int) int {
	res := nums[0]
	for preMin, preMax, i := nums[0], nums[0], 1; i < len(nums); i++ {
		curMin := min(min(preMin*nums[i], preMax*nums[i]), nums[i])
		curMax := max(max(preMin*nums[i], preMax*nums[i]), nums[i])
		preMin, preMax = curMin, curMax

		res = max(res, curMax)
	}
	return res
}

/**
 * 416. Partition Equal Subset Sum
 *
 * Given an integer array nums, return true if you can partition the
 * array into two subsets such that the sum of the elements in both subsets is equal or false otherwise
 *
 * DynamicProgramming, Time: O(n * sum), Space: O(sum)
 *     dp[i] = "can some of the elements seen so far sum to i?"
 *     target = sum of the nums in the array / 2: one subset reaching it
 *              leaves the rest summing to it too
 *
 *     Sum1 [a, b, c...], Sum2 [x] => Sum1 == Sum2
 *
 *     after num: dp[j] == true if dp[j] was already true, or dp[j - num] was
 *         base case: dp[0] = true
 */
func canPartition(nums []int) bool {
	totalSum := 0 // if total sum is odd, can't partition into equal subsets
	for _, num := range nums {
		totalSum += num
	}
	if totalSum%2 != 0 {
		return false
	}

	target := totalSum / 2
	dp := make([]bool, target+1)
	dp[0] = true // base case: sum 0 can always be achieved

	for _, num := range nums {
		// iterate backwards to ensure each number is only used once
		// same number used more than once violates the rules of 0/1 knapsack
		for j := target; j-num >= 0; j-- { // [num, ..., target]
			dp[j] = dp[j] || dp[j-num] // if Sum == j-num then theres Sum == j
		}
	}
	return dp[target]
}

// canPartitionMemoization: the same subset sum top-down. validPartition(t, i)
// asks whether some of nums[i:] sum to t, by skipping or taking nums[i], with
// each (t, i) cached.
// Time: O(n × sum)
// Space: O(n × sum) for the cache
func canPartitionMemoization(nums []int) bool {
	sum := 0
	for _, num := range nums {
		sum += num
	}
	if sum%2 == 1 {
		return false
	}

	cache := make(map[[2]int]bool)
	var validPartition func(int, int) bool
	validPartition = func(target, idx int) bool {
		if idx == len(nums) || target < 0 {
			return false
		}
		if target-nums[idx] == 0 {
			return true
		}

		key := [2]int{target, idx}
		if value, ok := cache[key]; ok {
			return value
		}

		cache[key] = validPartition(target, idx+1) || validPartition(target-nums[idx], idx+1)

		return cache[key]
	}

	return validPartition(sum/2, 0)
}

/**
 * 494. Target Sum
 *
 * Given an array of integers nums and an integer target,
 * return the number of ways to assign + and - signs to make the sum equal to target.
 *
 *     dp[index][value] stores num of ways to make the sum equal to value
 *
 * Sums run from -total to total, so they are stored at sum + total.
 *
 * Time: O(n × total)
 * Space: O(n × total)
 */
func findTargetSumWays(nums []int, target int) int {
	total := 0
	for _, num := range nums {
		total += num
	}
	if target > total || target < -total {
		return 0 // Out of possible range
	}

	offset := total // sum values can go negative, use an offset shift
	dp := make([][]int, len(nums)+1)
	for i := range dp {
		dp[i] = make([]int, 2*total+1) // range from -total to +total
	}

	dp[0][offset] = 1 // base case: 0 sum before starting
	// dp[0][0]         -total
	// dp[0][offset]    0
	// dp[0][2*offset]  total

	for i := 0; i < len(nums); i++ {
		for sum := -total; sum <= total; sum++ {
			curr := dp[i][sum+offset]
			if curr > 0 {
				dp[i+1][sum+nums[i]+offset] += curr
				dp[i+1][sum-nums[i]+offset] += curr
			}
		}
	}

	return dp[len(nums)][target+offset]
}

// findTargetSumWaysMemoization: the same count top-down, adding or
// subtracting each number in turn, with each (index, sum) cached.
// Time: O(n × total)
// Space: O(n × total) for the cache
func findTargetSumWaysMemoization(nums []int, target int) int {
	memo := map[[2]int]int{}

	var dfs func(int, int) int
	dfs = func(idx int, sum int) int {
		if idx == len(nums) {
			if sum == target {
				return 1
			}
			return 0
		}

		key := [2]int{idx, sum}
		if val, ok := memo[key]; ok {
			return val
		}

		add := dfs(idx+1, sum+nums[idx])
		subtract := dfs(idx+1, sum-nums[idx])

		memo[key] = add + subtract
		return memo[key]
	}

	return dfs(0, 0)
}
