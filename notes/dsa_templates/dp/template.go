// Package dp holds the bottom-up dynamic programming templates, one per
// state shape: linear, unbounded knapsack (minimize and count), 0/1
// knapsack, two sequences, intervals, and longest increasing subsequence.
// Each fixes four things: the state, the base case, the transition, and an
// iteration order that computes every state before anything reads it.
// Top-down memoization is in ../memoization. Lines marked SLOT change from
// problem to problem.
package dp

import (
	"math"
	"slices"
)

// Rob returns the most money from non-adjacent houses. dp[i] = max(dp[i-1],
// dp[i-2] + nums[i]): skip house i or take it. Only the last two states are
// read, so two variables replace the table. 198; 213 runs it twice; 70, 91,
// 746 and 740 share the shape.
func Rob(nums []int) int {
	prev2, prev1 := 0, 0 // dp[i-2], dp[i-1]
	for _, v := range nums {
		prev2, prev1 = prev1, max(prev1, prev2+v) // SLOT: the transition
	}
	return prev1
}

// CoinChange returns the fewest coins that sum to amount, or -1, with each
// coin usable any number of times (unbounded knapsack, minimizing).
// dp[a] = min over coins c of dp[a-c] + 1. 322, 279.
func CoinChange(coins []int, amount int) int {
	const inf = math.MaxInt / 2
	dp := make([]int, amount+1) // dp[0] = 0: no coins make 0
	for a := 1; a <= amount; a++ {
		dp[a] = inf
		for _, c := range coins {
			if c <= a {
				dp[a] = min(dp[a], dp[a-c]+1) // SLOT: the transition
			}
		}
	}
	if dp[amount] >= inf {
		return -1
	}
	return dp[amount]
}

// CountCombinations returns how many multisets of coins sum to amount.
// With coins in the outer loop each combination is counted once, since {1,2}
// and {2,1} are the same; swap the loops and it counts orderings (377).
// 518, 377.
func CountCombinations(coins []int, amount int) int {
	dp := make([]int, amount+1)
	dp[0] = 1                 // one way to make 0: no coins
	for _, c := range coins { // SLOT: coins outside → combinations, amounts outside → orderings
		for a := c; a <= amount; a++ {
			dp[a] += dp[a-c]
		}
	}
	return dp[amount]
}

// CanPartition reports whether nums splits into two equal-sum halves (0/1
// knapsack: can some subset reach total/2). Each item is used at most once,
// so the capacity loop runs downward and dp[s-v] still holds the value from
// before this item. 416; 494 counts with an offset; 1049, 474.
func CanPartition(nums []int) bool {
	total := 0
	for _, v := range nums {
		total += v
	}
	if total%2 != 0 {
		return false
	}
	target := total / 2
	dp := make([]bool, target+1)
	dp[0] = true
	for _, v := range nums {
		for s := target; s >= v; s-- { // downward: each item once
			dp[s] = dp[s] || dp[s-v] // SLOT: the transition
		}
	}
	return dp[target]
}

// LongestCommonSubsequence returns the LCS length of a and b. dp[i][j] is the
// answer for a[:i] and b[:j]: a match extends dp[i-1][j-1], otherwise drop a
// character from one side. Row 0 and column 0 are the empty-prefix base
// cases. 1143; 72, 583, 712, 97, 44 and 10 change the cell rule; 718 resets
// to 0 on a mismatch.
func LongestCommonSubsequence(a, b string) int {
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
	return dp[len(a)][len(b)]
}

// CountSubstrings counts palindromic substrings (interval DP). dp[i][j]
// reports whether s[i..j] is a palindrome: the ends match and the inside is
// one. An interval reads a shorter one inside it, so i runs downward.
// 647, 5, 516; 312 and 1039 pick a split point inside the interval.
func CountSubstrings(s string) int {
	n := len(s)
	dp := make([][]bool, n)
	for i := range dp {
		dp[i] = make([]bool, n)
	}
	count := 0
	for i := n - 1; i >= 0; i-- {
		for j := i; j < n; j++ {
			dp[i][j] = s[i] == s[j] && (j-i < 2 || dp[i+1][j-1]) // SLOT: the interval rule
			if dp[i][j] {
				count++
			}
		}
	}
	return count
}

// LengthOfLIS returns the length of the longest strictly increasing
// subsequence in O(n log n) (patience sorting). tails[k] is the smallest tail
// of any increasing subsequence of length k+1. Each value replaces the first
// tail >= it, or extends the list. 300; 354 sorts first; 1048 and 368 need
// the O(n²) dp[i] = 1 + max dp[j].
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
