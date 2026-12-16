package dp

// Linear DP: dp[i] describes a prefix (or the element at i), and the
// transition looks back a fixed number of steps or over all j < i.

// DecodeWays counts the ways to decode digits where 1..26 map to letters.
// dp[i] = ways for s[:i]: a valid last digit adds dp[i-1], a valid last pair
// (10..26) adds dp[i-2]. dp[0] = 1, the empty decoding. 91, 639, 70.
func DecodeWays(s string) int {
	prev2, prev1 := 0, 1 // dp[i-2], dp[i-1], starting at dp[-1] (unused), dp[0]
	for i := 1; i <= len(s); i++ {
		cur := 0
		if s[i-1] != '0' { // SLOT: which last steps are valid
			cur = prev1
		}
		if i >= 2 {
			if pair := int(s[i-2]-'0')*10 + int(s[i-1]-'0'); pair >= 10 && pair <= 26 {
				cur += prev2
			}
		}
		prev2, prev1 = prev1, cur
	}
	return prev1
}

// MaxSubArray returns the largest sum of a non-empty subarray (Kadane).
// dp[i] = best sum of a subarray ending at i: extend the previous one or
// start fresh at i. The answer is the max over all i, not dp[n-1]. 53, 918
// (circular: total minus the minimum subarray), 1749.
func MaxSubArray(nums []int) int {
	endingHere, best := nums[0], nums[0]
	for _, x := range nums[1:] {
		endingHere = max(x, endingHere+x)
		best = max(best, endingHere)
	}
	return best
}

// MaxProduct returns the largest product of a non-empty subarray. A negative
// number turns the smallest product into the largest, so track both the max
// and the min ending at i. 152, 1567.
func MaxProduct(nums []int) int {
	hi, lo, best := nums[0], nums[0], nums[0]
	for _, x := range nums[1:] {
		hi, lo = max(x, hi*x, lo*x), min(x, hi*x, lo*x) // both read the old hi and lo
		best = max(best, hi)
	}
	return best
}

// WordBreak reports whether s splits into dictionary words, bottom-up.
// dp[i] = s[:i] splits; dp[i] holds if some dp[j] holds and s[j:i] is a
// word. Only the last maxLen positions can start a word ending at i. 139,
// 140, 472; ../memoization has the top-down version.
func WordBreak(s string, words []string) bool {
	dict := make(map[string]bool, len(words))
	maxLen := 0
	for _, w := range words {
		dict[w] = true
		maxLen = max(maxLen, len(w))
	}
	dp := make([]bool, len(s)+1)
	dp[0] = true
	for i := 1; i <= len(s); i++ {
		for j := max(0, i-maxLen); j < i && !dp[i]; j++ {
			dp[i] = dp[j] && dict[s[j:i]] // SLOT: the transition over j < i
		}
	}
	return dp[len(s)]
}
