package dp

// Interval DP: dp[i][j] describes the substring or subarray i..j, built from
// shorter intervals inside it. Every state reads intervals that start later
// or end earlier, so iterate i downward and j upward, or by length. Some
// problems peel the ends (palindromes); others try every split point k
// (burst balloons, matrix-chain order).

// CountSubstrings counts palindromic substrings. pal[i][j] holds when the
// ends match and the inside is a palindrome (or has length < 2). 647, 5;
// expanding around centres (../string) does the same in O(1) space.
func CountSubstrings(s string) int {
	n := len(s)
	pal := make([][]bool, n)
	for i := range pal {
		pal[i] = make([]bool, n)
	}
	count := 0
	for i := n - 1; i >= 0; i-- {
		for j := i; j < n; j++ {
			pal[i][j] = s[i] == s[j] && (j-i < 2 || pal[i+1][j-1]) // SLOT: the interval rule
			if pal[i][j] {
				count++
			}
		}
	}
	return count
}

// LongestPalindromeSubseq returns the longest palindromic subsequence
// length. Matching ends add 2 to the inside; otherwise drop one end.
// 516, 1312 (insertions = n - LPS), 1216.
func LongestPalindromeSubseq(s string) int {
	n := len(s)
	dp := make([][]int, n)
	for i := range dp {
		dp[i] = make([]int, n)
	}
	for i := n - 1; i >= 0; i-- {
		dp[i][i] = 1
		for j := i + 1; j < n; j++ {
			if s[i] == s[j] {
				dp[i][j] = dp[i+1][j-1] + 2 // dp[i+1][i] is 0 for j = i+1
			} else {
				dp[i][j] = max(dp[i+1][j], dp[i][j-1])
			}
		}
	}
	return dp[0][n-1]
}

// MaxCoins returns the most coins from bursting every balloon, where
// bursting k earns left·k·right with its current neighbours. Choose k as the
// LAST balloon burst in the open interval (l, r): its neighbours are then l
// and r, and the two sides are independent. Pad with a 1 at each end and
// iterate by interval length. 312, 1039, 1000, 546.
func MaxCoins(nums []int) int {
	v := make([]int, 0, len(nums)+2)
	v = append(v, 1)
	v = append(v, nums...)
	v = append(v, 1)
	n := len(v)
	dp := make([][]int, n) // dp[l][r]: best for the balloons strictly between l and r
	for i := range dp {
		dp[i] = make([]int, n)
	}
	for length := 2; length < n; length++ {
		for l := 0; l+length < n; l++ {
			r := l + length
			for k := l + 1; k < r; k++ { // SLOT: the split and its cost
				dp[l][r] = max(dp[l][r], dp[l][k]+dp[k][r]+v[l]*v[k]*v[r])
			}
		}
	}
	return dp[0][n-1]
}
