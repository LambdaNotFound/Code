// Package dp is a deep dive into dynamic programming. This file shows the
// method on one problem solved every way: plain recursion, top-down
// memoization, a bottom-up table, constant space, and reconstructing the
// choices. Each other file holds one family of state shapes:
//
//	linear.go         dp[i] over a prefix              91, 53, 152, 139
//	knapsack.go       dp[capacity] over items          0/1, unbounded, counting
//	sequences.go      dp[i][j] over two prefixes       1143, 72, 44, 300
//	grid.go           dp[r][c] over cells              63, 64, 221
//	interval.go       dp[i][j] over a substring        647, 516, 312
//	state_machine.go  a few states per step            309, 714, 188
//	tree.go           a tuple per subtree              337
//	digit.go          (position, tight, state)         233
//
// Bitmask DP is in ../bitmask and a generic memo helper in ../memoization.
// Lines marked SLOT change from problem to problem.
//
// The method, in order:
//  1. State: say in words what one value means ("the most money from the
//     first i houses").
//  2. Transition: write a state from smaller ones by asking what the last
//     decision was (rob house i-1 or not).
//  3. Base cases: the states the transition can't reach (0 and 1 houses).
//  4. Order: recursion with a memo finds it for you; a table must compute
//     every input of a state before the state.
//  5. Answer: name the state (or the max over states) that answers it.
//  6. Space: if a state reads only the last row or the last few steps, keep
//     only those.
package dp

import "slices"

// RobNaive is the recurrence run as plain recursion. best(i) is the most
// money from the first i houses: skip house i-1, or rob it and skip i-2.
// Both branches recompute the same states, so it takes O(φ^n) time. It is
// the specification the faster versions must match.
func RobNaive(nums []int) int {
	var best func(i int) int
	best = func(i int) int {
		if i == 0 {
			return 0
		}
		if i == 1 {
			return nums[0]
		}
		return max(best(i-1), best(i-2)+nums[i-1])
	}
	return best(len(nums))
}

// RobMemo is top-down: the same recursion with each state cached the first
// time, so each of the n+1 states is computed once. O(n) time, O(n) memo
// plus O(n) recursion depth. Top-down only visits reachable states and
// needs no thought about order. 198.
func RobMemo(nums []int) int {
	memo := make([]int, len(nums)+1)
	for i := range memo {
		memo[i] = -1 // not computed; every real answer is >= 0
	}
	var best func(i int) int
	best = func(i int) int {
		if i == 0 {
			return 0
		}
		if i == 1 {
			return nums[0]
		}
		if memo[i] < 0 {
			memo[i] = max(best(i-1), best(i-2)+nums[i-1]) // SLOT: the transition
		}
		return memo[i]
	}
	return best(len(nums))
}

// RobTable is bottom-up: dp[i] is best(i), filled in increasing i so both
// inputs exist before each state. O(n) time and space, no recursion, and
// the table stays available to reconstruct the choices (RobHouses).
func RobTable(nums []int) int {
	return robTable(nums)[len(nums)]
}

func robTable(nums []int) []int {
	dp := make([]int, len(nums)+1)
	dp[1] = nums[0]
	for i := 2; i <= len(nums); i++ {
		dp[i] = max(dp[i-1], dp[i-2]+nums[i-1])
	}
	return dp
}

// Rob keeps only the two states the transition reads: O(n) time, O(1)
// space. This is the version to write once the table works. 198, 213 (run
// it on nums[1:] and nums[:n-1]), 740, 2560.
func Rob(nums []int) int {
	prev2, prev1 := 0, 0 // best(i-2), best(i-1)
	for _, v := range nums {
		prev2, prev1 = prev1, max(prev1, prev2+v)
	}
	return prev1
}

// RobHouses returns the indices of a best set of houses. Walk the table back
// from the answer: if dp[i] equals dp[i-1], skipping house i-1 was optimal;
// otherwise it was robbed, so jump two back. The O(1)-space version can't
// do this: it threw the table away.
func RobHouses(nums []int) []int {
	dp := robTable(nums)
	var houses []int
	for i := len(nums); i > 0; {
		if dp[i] == dp[i-1] {
			i--
		} else {
			houses = append(houses, i-1)
			i -= 2
		}
	}
	slices.Reverse(houses)
	return houses
}
