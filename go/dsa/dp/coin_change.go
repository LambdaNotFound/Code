package dp

import "math"

/**
 * 322. Coin Change
 * Return the fewest number of coins that you need to make up that amount.
 * If that amount of money cannot be made up by any combination of the coins, return -1.
 *
 * You may assume that you have an infinite number of each kind of coin.
 *
 * DynamicProgramming
 *     dp[i] stores the minimum number of coins used for amount i:
 *     coins[j] is the jth coin
 *
 *     dp[i] = min(dp[i], dp[i - coins[j]] + 1) if (i - coins[j] >= 0)
 *         base case: dp[0] = 0
 *
 * Time: O(amount × len(coins))
 * Space: O(amount)
 */
func coinChange(coins []int, target int) int {
	dp := make([]int, target+1)
	for i := 1; i < target+1; i++ {
		dp[i] = math.MaxInt
	}

	for amount := 1; amount < target+1; amount++ { // loop order can be swapped
		for _, coin := range coins {
			if amount-coin >= 0 && dp[amount-coin] != math.MaxInt {
				dp[amount] = min(dp[amount], 1+dp[amount-coin])
			}
		}
	}

	if dp[target] == math.MaxInt {
		return -1
	}
	return dp[target]
}

// coinChangeNaive: plain recursion, trying every coin as the next one. It
// solves the same remainders again and again, so it is exponential; it is
// here for comparison, and LeetCode's limits time it out.
// Time: O(len(coins)^(amount / smallest coin))
// Space: O(amount / smallest coin) for the recursion
func coinChangeNaive(coins []int, amount int) int {
	var dfs func(remain int) int
	dfs = func(remain int) int {
		if remain == 0 {
			return 0
		}
		numberOfCoins := math.MaxInt32 // stays this when no coin fits
		for _, c := range coins {
			if c > remain {
				continue
			}
			numberOfCoins = min(numberOfCoins, 1+dfs(remain-c))
		}
		return numberOfCoins
	}
	numberOfCoins := dfs(amount)
	if numberOfCoins >= math.MaxInt32 {
		return -1
	}
	return numberOfCoins
}

// coinChangeRecursionMemoization: the naive recursion with each remainder's
// answer cached, so every remainder is solved once.
// Time: O(amount × len(coins))
// Space: O(amount) for the cache and the recursion
func coinChangeRecursionMemoization(coins []int, amount int) int {
	memo := make([]*int, amount+1)
	var dfs func(remain int) int
	dfs = func(remain int) int {
		if memo[remain] != nil {
			return *memo[remain]
		}
		if remain == 0 {
			return 0
		}
		numberOfCoins := math.MaxInt32 // stays this when no coin fits
		for _, c := range coins {
			if c > remain {
				continue
			}
			numberOfCoins = min(numberOfCoins, 1+dfs(remain-c))
		}
		memo[remain] = &numberOfCoins
		return numberOfCoins
	}
	numberOfCoins := dfs(amount)
	if numberOfCoins >= math.MaxInt32 {
		return -1
	}
	return numberOfCoins
}

// coinChange2DDP: the unbounded-knapsack table. dp[c][a] is the fewest coins
// for amount a using only the first c coins: skip coin c, or use it once more
// and stay on row c.
// Time: O(amount × len(coins))
// Space: O(amount × len(coins))
func coinChange2DDP(coins []int, amount int) int {
	dp := make([][]int, len(coins)+1)
	for i := range dp {
		dp[i] = make([]int, amount+1)
	}
	for i := 1; i <= amount; i++ {
		dp[0][i] = math.MaxInt32
	}

	for c := 1; c <= len(coins); c++ {
		for a := 1; a <= amount; a++ {
			if a >= coins[c-1] {
				dp[c][a] = min(dp[c-1][a], 1+dp[c][a-coins[c-1]])
			} else {
				dp[c][a] = dp[c-1][a]
			}
		}
	}

	if dp[len(coins)][amount] >= math.MaxInt32 {
		return -1
	}
	return dp[len(coins)][amount]
}

// coinChange1DDP: the 2-D table folded onto one row, coins in the outer loop.
// Amounts rise within a coin's pass, so dp[a-c] may already use that coin:
// coins are unlimited.
// Time: O(amount × len(coins))
// Space: O(amount)
func coinChange1DDP(coins []int, amount int) int {
	dp := make([]int, amount+1)
	for i := 1; i <= amount; i++ {
		dp[i] = math.MaxInt32
	}

	for _, c := range coins {
		for a := 1; a <= amount; a++ {
			if a >= c {
				dp[a] = min(dp[a], 1+dp[a-c])
			}
		}
	}

	if dp[amount] >= math.MaxInt32 {
		return -1
	}
	return dp[amount]
}

/**
 * 518. Coin Change II => 39. Combination Sum
 *
 * Return the number of combinations that make up that amount.
 * If that amount of money cannot be made up by any combination of the coins, return 0.
 *
 * Coins go in the outer loop, so each combination is counted once, in coin
 * order; with amounts outside, as in 377, every ordering would count.
 *
 * Time: O(amount × len(coins))
 * Space: O(amount)
 */
func change(amount int, coins []int) int {
	dp := make([]int, amount+1)
	dp[0] = 1
	for _, c := range coins { // coins outer → each coin considered in fixed order
		for a := 1; a <= amount; a++ {
			if a >= c {
				dp[a] += dp[a-c]
			}
		}
	}
	return dp[amount]
}

// changeNaive: plain recursion. At each coin, either use it once more and
// stay on it, or move past it for good. Exponential, for comparison only.
// Time: O(2^(amount / smallest coin + len(coins)))
// Space: O(amount / smallest coin + len(coins)) for the recursion
func changeNaive(amount int, coins []int) int {
	var dfs func(amount, pos int) int
	dfs = func(amount, pos int) int {
		if amount == 0 {
			return 1
		}
		if amount < 0 {
			return 0
		}
		if pos == len(coins) {
			return 0
		}
		return dfs(amount-coins[pos], pos) + dfs(amount, pos+1)
	}
	return dfs(amount, 0)
}

// changeRecursionMemoization: the naive recursion with each (coin, amount)
// pair's count cached.
// Time: O(amount × len(coins))
// Space: O(amount × len(coins)) for the cache
func changeRecursionMemoization(amount int, coins []int) int {
	memo := make([][]*int, len(coins))
	for i := range memo {
		memo[i] = make([]*int, amount+1)
	}
	var dfs func(amount, pos int) int
	dfs = func(amount, pos int) int {
		if amount == 0 {
			return 1
		}
		if amount < 0 {
			return 0
		}
		if pos == len(coins) {
			return 0
		}
		if memo[pos][amount] != nil {
			return *memo[pos][amount]
		}
		res := dfs(amount-coins[pos], pos) + dfs(amount, pos+1)
		memo[pos][amount] = &res
		return res
	}
	return dfs(amount, 0)
}

// change2DDP: the table behind change. dp[c][a] counts the ways to make a from
// the first c coins: those that skip coin c, plus those that use it again.
// Time: O(amount × len(coins))
// Space: O(amount × len(coins))
func change2DDP(amount int, coins []int) int {
	dp := make([][]int, len(coins)+1)
	for i := range dp {
		dp[i] = make([]int, amount+1)
		dp[i][0] = 1
	}

	for c := 1; c <= len(coins); c++ {
		for a := 1; a <= amount; a++ {
			if a >= coins[c-1] {
				dp[c][a] = dp[c-1][a] + dp[c][a-coins[c-1]]
			} else {
				dp[c][a] = dp[c-1][a]
			}
		}
	}
	return dp[len(coins)][amount]
}
