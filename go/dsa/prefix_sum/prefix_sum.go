package prefixsum

/**
 * 238. Product of Array Except Self
 *
 * answer[i] is the product of everything left of i times everything right
 * of i, so build both and multiply, with no division.
 *
 * [a, b, c, d]
 *
 * LEFT  [1      a     ab     abc]    prefix
 * RIGHT [bcd    cd    d       1 ]    suffix
 * ANS   [bcd    acd   abd    abc]
 *
 * Time: O(n)
 * Space: O(n) for the two product arrays
 */
func productExceptSelf(nums []int) []int {
	n := len(nums)
	prefix := make([]int, n)
	suffix := make([]int, n)
	prefix[0] = 1
	for i := 1; i < n; i++ {
		prefix[i] = prefix[i-1] * nums[i-1]
	}
	suffix[n-1] = 1
	for i := n - 2; i >= 0; i-- {
		suffix[i] = suffix[i+1] * nums[i+1]
	}
	result := make([]int, n)
	for i := range result {
		result[i] = prefix[i] * suffix[i]
	}
	return result
}

// Follow-up, O(1) extra space (the output array doesn't count): build the
// left products in the answer itself, then sweep from the right, multiplying
// each entry by a running product of the suffix.
// Time: O(n)
// Space: O(1) besides the output
func productExceptSelfConstantSpace(nums []int) []int {
	n := len(nums)
	answer := make([]int, n)
	answer[0] = 1
	for i := 1; i < n; i++ {
		answer[i] = answer[i-1] * nums[i-1]
	}
	right := 1 // product of nums[i+1:]
	for i := n - 1; i >= 0; i-- {
		answer[i] *= right
		right *= nums[i]
	}
	return answer
}

/**
 * 525. Contiguous Array
 *
 * Count a 0 as -1 and a 1 as +1: a subarray with as many 0s as 1s then sums
 * to 0, so it lies between two equal prefix sums. Keep the first index of
 * each prefix sum; a repeat at i closes a subarray of length i - first.
 *
 * Time: O(n)
 * Space: O(n)
 */
func findMaxLength(nums []int) int {
	// firstSeen[prefixSum] = earliest index where this prefix sum occurred
	firstSeen := map[int]int{0: -1} // base case: sum=0 seen before index 0

	prefixSum := 0
	maxLen := 0

	for i, num := range nums {
		// transform: 0 → -1, 1 → +1
		if num == 0 {
			prefixSum--
		} else {
			prefixSum++
		}

		if firstIdx, seen := firstSeen[prefixSum]; seen {
			// same prefix sum seen before → subarray [firstIdx+1..i] has sum 0
			maxLen = max(maxLen, i-firstIdx)
		} else {
			// first time seeing this prefix sum — record earliest index
			firstSeen[prefixSum] = i
		}
	}

	return maxLen
}

// The same first-seen map over an explicit prefix array, prefix[i] the sum of
// nums[:i], so index 0 holds the empty prefix in place of the -1 base case.
// Time: O(n)
// Space: O(n)
func findMaxLengthAlt(nums []int) int {
	n := len(nums)
	prefix := make([]int, n+1)
	for i, num := range nums {
		if num == 0 {
			prefix[i+1] = prefix[i] - 1
		} else {
			prefix[i+1] = prefix[i] + 1
		}
	}
	firstSeen := make(map[int]int)
	maxLen := 0
	for i, s := range prefix {
		if j, ok := firstSeen[s]; ok {
			maxLen = max(maxLen, i-j)
		} else {
			firstSeen[s] = i
		}
	}
	return maxLen
}

/**
 * 560. Subarray Sum Equals K
 *
 * nums[i:j] sums to k when prefixSum[j] - prefixSum[i] == k. Values can be
 * negative, so a sliding window can't decide when to shrink; instead each
 * prefix sum counts the earlier prefix sums equal to prefixSum - k.
 *
 * Time: O(n)
 * Space: O(n)
 */
func subarraySum(nums []int, k int) int {
	// prefixSumFreq[sum] = how many prefixes seen so far have this sum
	prefixSumFreq := map[int]int{0: 1} // base case: empty prefix has sum 0
	prefixSum := 0
	count := 0

	// Instead of checking all pairs, use a hashmap to look up
	// the complement in O(1):
	// prefixSum[j] - prefixSum[i] = k
	// => prefixSum[i] = prefixSum[j] - k
	for _, num := range nums {
		prefixSum += num

		// how many previous prefixSums equal prefixSum-k?
		// each one forms a valid subarray ending at current index
		count += prefixSumFreq[prefixSum-k]

		// record current prefix sum
		prefixSumFreq[prefixSum]++
	}

	return count
}

// Brute force: build the prefix sums, then check every pair (i, j).
// Time: O(n²)
// Space: O(n)
func subarraySumNaive(nums []int, k int) int {
	n := len(nums)
	prefixSum := make([]int, n+1)
	for i, num := range nums {
		prefixSum[i+1] = prefixSum[i] + num
	}

	count := 0
	for i := 0; i < n; i++ {
		for j := i + 1; j <= n; j++ {
			if prefixSum[j]-prefixSum[i] == k {
				count++
			}
		}
	}

	return count
}

/**
 * 930. Binary Subarrays With Sum
 *
 * Count subarrays ending at j with sum == goal:
 * [0, ..., i]            prefixSum[i]
 * [0, ..., ..., j]       prefixSum[j]
 *            delta       the subarray's sum
 * prefixSum[j] - prefixSum[i] == goal, so look up prefixSum[j] - goal.
 * Add prefixSum[j] to the map AFTER the lookup: before it, goal == 0 would
 * also count the empty subarray.
 *
 * Time: O(n)
 * Space: O(n)
 */
func numSubarraysWithSum(nums []int, goal int) int {
	countMap, prefixSum := map[int]int{0: 1}, 0
	count := 0
	for _, num := range nums {
		prefixSum += num

		count += countMap[prefixSum-goal]
		countMap[prefixSum]++
	}
	return count
}

// Brute force: every pair of prefix sums.
// Time: O(n²)
// Space: O(n)
func numSubarraysWithSumNaive(nums []int, goal int) int {
	n := len(nums)
	prefixSum := make([]int, n+1)
	for i := 0; i < n; i++ {
		prefixSum[i+1] = prefixSum[i] + nums[i]
	}

	count := 0
	for start := 0; start <= n; start++ {
		for end := start + 1; end <= n; end++ {
			if prefixSum[end]-prefixSum[start] == goal {
				count++
			}
		}
	}
	return count
}

/**
 * 523. Continuous Subarray Sum
 *
 * its length is at least two, and the sum of the elements of the subarray is a multiple of k.
 *
 * Math: (a - b) % k == 0  ↔  a % k == b % k
 *
 * Time: O(n)
 * Space: O(min(n, k)), one entry per remainder seen
 */
func checkSubarraySum(nums []int, k int) bool {
	prefixSum := 0
	remainderToIndex := map[int]int{0: -1} // remainder -> earliest index where this remainder was seen

	for i, num := range nums {
		prefixSum += num
		remainder := prefixSum % k
		if firstIdx, found := remainderToIndex[remainder]; found {
			if i-firstIdx >= 2 { // subarray nums[firstIdx+1 .. i] has length i - firstIdx
				return true
			}
		} else {
			remainderToIndex[remainder] = i
		}
	}
	return false
}

// Brute force: every pair of prefix sums at least two apart.
// Time: O(n²)
// Space: O(n)
func checkSubarraySumNaive(nums []int, k int) bool {
	n := len(nums)
	prefixSum := make([]int, n+1)
	for i := 1; i <= n; i++ {
		prefixSum[i] = prefixSum[i-1] + nums[i-1]
	}

	for i := 0; i <= n; i++ {
		for j := i + 2; j <= n; j++ {
			if (prefixSum[j]-prefixSum[i])%k == 0 {
				return true
			}
		}
	}
	return false
}
