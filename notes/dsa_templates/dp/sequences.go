package dp

import "slices"

// Sequence DP: dp[i][j] describes the prefixes a[:i] and b[:j], with a row
// and column of padding for the empty prefixes. The cell rule looks at the
// last characters: match, or drop one from either side. LIS, one sequence
// against itself, closes the file.

// lcsTable returns dp with dp[i][j] = LCS length of a[:i] and b[:j].
func lcsTable(a, b string) [][]int {
	dp := make([][]int, len(a)+1)
	for i := range dp {
		dp[i] = make([]int, len(b)+1)
	}
	for i := 1; i <= len(a); i++ {
		for j := 1; j <= len(b); j++ {
			if a[i-1] == b[j-1] { // SLOT: the cell rule
				dp[i][j] = dp[i-1][j-1] + 1
			} else {
				dp[i][j] = max(dp[i-1][j], dp[i][j-1])
			}
		}
	}
	return dp
}

// LongestCommonSubsequence returns the LCS length. 1143; 583 and 712 are
// deletions around it; 1035 is the same problem on lines.
func LongestCommonSubsequence(a, b string) int {
	return lcsTable(a, b)[len(a)][len(b)]
}

// LCSString returns one longest common subsequence by walking the table
// back from (len(a), len(b)): a match was taken, so step diagonally;
// otherwise step toward whichever neighbour holds the same value. 1092
// (shortest common supersequence) walks the same way and keeps both sides.
func LCSString(a, b string) string {
	dp := lcsTable(a, b)
	out := make([]byte, 0, dp[len(a)][len(b)])
	for i, j := len(a), len(b); i > 0 && j > 0; {
		switch {
		case a[i-1] == b[j-1]:
			out = append(out, a[i-1])
			i, j = i-1, j-1
		case dp[i-1][j] >= dp[i][j-1]:
			i--
		default:
			j--
		}
	}
	slices.Reverse(out)
	return string(out)
}

// MinDistance returns the edit distance (insert, delete, replace) with one
// rolling row. row[j] holds dp[i-1][j] until it is overwritten with
// dp[i][j]; dp[i-1][j-1] would be lost by then, so diag saves it. 72, 161,
// 1035.
func MinDistance(a, b string) int {
	row := make([]int, len(b)+1)
	for j := range row {
		row[j] = j // dp[0][j]: insert j characters
	}
	for i := 1; i <= len(a); i++ {
		diag := row[0] // dp[i-1][0]
		row[0] = i     // dp[i][0]: delete i characters
		for j := 1; j <= len(b); j++ {
			up := row[j] // dp[i-1][j]
			if a[i-1] == b[j-1] {
				row[j] = diag
			} else {
				row[j] = 1 + min(diag, up, row[j-1]) // replace, delete, insert
			}
			diag = up
		}
	}
	return row[len(b)]
}

// IsMatch reports whether s matches a wildcard pattern where '?' matches one
// character and '*' any sequence. dp[i][j] = s[:i] matches p[:j]; '*'
// either matches nothing (dp[i][j-1]) or one more character (dp[i-1][j]).
// 44; 10 (regex: '*' repeats the previous element) changes only that case.
func IsMatch(s, p string) bool {
	dp := make([][]bool, len(s)+1)
	for i := range dp {
		dp[i] = make([]bool, len(p)+1)
	}
	dp[0][0] = true
	for j := 1; j <= len(p) && p[j-1] == '*'; j++ {
		dp[0][j] = true // only a run of '*' matches the empty string
	}
	for i := 1; i <= len(s); i++ {
		for j := 1; j <= len(p); j++ {
			switch p[j-1] { // SLOT: the pattern's cell rules
			case '*':
				dp[i][j] = dp[i][j-1] || dp[i-1][j]
			case '?', s[i-1]:
				dp[i][j] = dp[i-1][j-1]
			}
		}
	}
	return dp[len(s)][len(p)]
}

// LengthOfLIS returns the length of the longest strictly increasing
// subsequence in O(n log n). The O(n²) DP is dp[i] = 1 + max dp[j] over
// j < i with nums[j] < nums[i]; patience sorting keeps instead tails[k], the
// smallest tail of any increasing subsequence of length k+1, which stays
// sorted, so each value binary-searches its place. 300, 354 (sort, then LIS
// on the second key), 1671; 673 and 368 need the O(n²) form.
func LengthOfLIS(nums []int) int {
	var tails []int
	for _, v := range nums {
		i, _ := slices.BinarySearch(tails, v) // first tail >= v. SLOT: > v for non-decreasing
		if i == len(tails) {
			tails = append(tails, v)
		} else {
			tails[i] = v
		}
	}
	return len(tails)
}
