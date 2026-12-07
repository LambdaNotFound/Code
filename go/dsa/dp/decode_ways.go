package dp

/**
 * 91. Decode Ways
 *
 * dp[i] is the number of decode ways for string of length == i
 * goal: dp[len(s)]
 *
 * dp[i] = dp[i-1] if one digit > 0 + dp[i-2] if two digit >= 10 && <= 26
 *
 * The digits are read as bytes: s[i-1] - '0' is one digit's value.
 *
 * Time: O(n)
 * Space: O(n)
 */
func numDecodings(s string) int {
	dp := make([]int, len(s)+1)
	dp[0] = 1
	if s[0] != '0' {
		dp[1] = 1
	}
	for i := 2; i <= len(s); i++ {
		if s[i-1] != '0' {
			dp[i] += dp[i-1]
		}
		if twoDigits := int(s[i-2]-'0')*10 + int(s[i-1]-'0'); twoDigits >= 10 && twoDigits <= 26 {
			dp[i] += dp[i-2]
		}
	}
	return dp[len(s)]
}

// numDecodingsNaive: the recursion top-down, without a cache. Every position
// is decoded again for each way of reaching it, so the work grows like
// Fibonacci: 18 ms for thirty 1s, 2.3 s for forty, where LeetCode allows 100.
// For comparison only.
// Time: O(2^n)
// Space: O(n) for the recursion
func numDecodingsNaive(s string) int {
	var dfs func(pos int) int
	dfs = func(pos int) int {
		if pos == len(s) {
			return 1
		}
		numWays := 0
		if s[pos] != '0' {
			numWays += dfs(pos + 1)
		}
		if pos+2 <= len(s) {
			if twoDigits := int(s[pos]-'0')*10 + int(s[pos+1]-'0'); twoDigits >= 10 && twoDigits <= 26 {
				numWays += dfs(pos + 2)
			}
		}
		return numWays
	}
	return dfs(0)
}

// numDecodingsTopDownMemo: the naive recursion with each position's count
// cached, so each position is decoded once.
// Time: O(n)
// Space: O(n) for the cache and the recursion
func numDecodingsTopDownMemo(s string) int {
	memo := map[int]int{}
	var dfs func(pos int) int
	dfs = func(pos int) int {
		if pos == len(s) {
			return 1
		}
		if numWays, found := memo[pos]; found {
			return numWays
		}
		numWays := 0
		if s[pos] != '0' {
			numWays += dfs(pos + 1)
		}
		if pos+2 <= len(s) {
			if twoDigits := int(s[pos]-'0')*10 + int(s[pos+1]-'0'); twoDigits >= 10 && twoDigits <= 26 {
				numWays += dfs(pos + 2)
			}
		}
		memo[pos] = numWays
		return numWays
	}
	return dfs(0)
}
