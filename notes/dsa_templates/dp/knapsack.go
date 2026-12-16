package dp

import "math"

// Knapsack DP: items, each with a size, filling a capacity. The state is the
// capacity used, dp[c], and the item loop wraps the capacity loop. Two
// switches decide everything:
//
//	each item once (0/1)      capacity loop runs DOWN, so dp[c-w] is from before this item
//	any number of times       capacity loop runs UP, so dp[c-w] may already include it
//	count combinations        items outside, capacity inside
//	count orderings           capacity outside, items inside

// Knapsack01 returns the best total value within capacity, each item at
// most once. dp[c] = best value using capacity c over the items so far. The
// 2-D form dp[i][c] = max(dp[i-1][c], dp[i-1][c-w]+v) reads only row i-1,
// which is what makes the single row with a downward loop correct.
func Knapsack01(weights, values []int, capacity int) int {
	dp := make([]int, capacity+1)
	for i, w := range weights {
		for c := capacity; c >= w; c-- { // down: item i used at most once
			dp[c] = max(dp[c], dp[c-w]+values[i]) // SLOT: the combine
		}
	}
	return dp[capacity]
}

// CanPartition reports whether nums splits into two equal-sum halves: can a
// subset reach total/2. The 0/1 shape with OR as the combine. 416, 1049,
// 2035.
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
		for s := target; s >= v; s-- {
			dp[s] = dp[s] || dp[s-v]
		}
	}
	return dp[target]
}

// FindTargetSumWays counts the ways to sign each number + or - to reach
// target. If P is the sum of the + group, P - (total - P) = target, so count
// subsets summing to (total + target) / 2: the 0/1 shape with + as the
// combine. A 0 doubles the count, which the downward loop handles. 494, 474.
func FindTargetSumWays(nums []int, target int) int {
	total := 0
	for _, v := range nums {
		total += v
	}
	if target > total || target < -total || (total+target)%2 != 0 {
		return 0
	}
	p := (total + target) / 2
	dp := make([]int, p+1)
	dp[0] = 1
	for _, v := range nums {
		for s := p; s >= v; s-- {
			dp[s] += dp[s-v]
		}
	}
	return dp[p]
}

// CoinChange returns the fewest coins summing to amount, or -1, each coin
// reusable: the unbounded shape with min as the combine, the capacity loop
// running up. MaxInt/2 marks "unreachable" so +1 can't overflow. 322, 279.
func CoinChange(coins []int, amount int) int {
	const inf = math.MaxInt / 2
	dp := make([]int, amount+1)
	for a := 1; a <= amount; a++ {
		dp[a] = inf
		for _, c := range coins {
			if c <= a {
				dp[a] = min(dp[a], dp[a-c]+1)
			}
		}
	}
	if dp[amount] >= inf {
		return -1
	}
	return dp[amount]
}

// CountCombinations counts the multisets of coins summing to amount. Coins
// in the outer loop fix an order of use, so {1,2} and {2,1} count once. 518.
func CountCombinations(coins []int, amount int) int {
	dp := make([]int, amount+1)
	dp[0] = 1
	for _, c := range coins {
		for a := c; a <= amount; a++ { // up: coin c reusable
			dp[a] += dp[a-c]
		}
	}
	return dp[amount]
}

// CountOrderings counts the sequences of numbers summing to target, where
// order matters. Amounts in the outer loop let any number come last, so
// (1,2) and (2,1) both count. 377, 70 (steps of 1 and 2).
func CountOrderings(nums []int, target int) int {
	dp := make([]int, target+1)
	dp[0] = 1
	for a := 1; a <= target; a++ {
		for _, v := range nums {
			if v <= a {
				dp[a] += dp[a-v]
			}
		}
	}
	return dp[target]
}
