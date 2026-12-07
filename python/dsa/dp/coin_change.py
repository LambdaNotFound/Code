"""
LeetCode DP problems: coin change I and II

translated from go/dsa/dp/coin_change.go
"""

import math
from functools import cache


class Solution:
    """
    322. Coin Change
    Return the fewest number of coins that you need to make up that amount.
    If that amount of money cannot be made up by any combination of the coins, return -1.

    You may assume that you have an infinite number of each kind of coin.

    DynamicProgramming
        dp[i] stores the minimum number of coins used for amount i:

        dp[i] = min(dp[i - coin] + 1) over the coins that fit
            base case: dp[0] = 0

    math.inf marks an amount no coins make, and min's default covers an
    amount that no coin fits into.

    Time: O(amount × len(coins))
    Space: O(amount)
    translated from go/dsa/dp/coin_change.go
    """

    def coinChange(self, coins: list[int], amount: int) -> int:
        dp = [0] + [math.inf] * amount
        for a in range(1, amount + 1):
            dp[a] = min((dp[a - coin] + 1 for coin in coins if coin <= a), default=math.inf)
        return -1 if dp[amount] == math.inf else dp[amount]

    # coinChangeNaive: plain recursion, trying every coin as the next one. It
    # solves the same remainders again and again, so it is exponential; it is
    # here for comparison, and LeetCode's limits time it out.
    # Time: O(len(coins)^(amount / smallest coin))
    # Space: O(amount / smallest coin) for the recursion
    def coinChangeNaive(self, coins: list[int], amount: int) -> int:
        def dfs(remain: int) -> float:
            if remain == 0:
                return 0
            return min((1 + dfs(remain - c) for c in coins if c <= remain), default=math.inf)

        fewest = dfs(amount)
        return -1 if fewest == math.inf else int(fewest)

    # coinChangeRecursionMemoization: the naive recursion with each
    # remainder's answer cached by functools.cache. Each call nests one deeper
    # per coin taken. Python stops at 1,000 nested calls, and on 3.10 the
    # cache wrapper counts as one too: measured with a coin of 1, it reaches
    # amount 496 on 3.10 and 995 on 3.12. The table above covers LeetCode's
    # 10⁴.
    # Time: O(amount × len(coins))
    # Space: O(amount) for the cache and the recursion
    def coinChangeRecursionMemoization(self, coins: list[int], amount: int) -> int:
        @cache
        def dfs(remain: int) -> float:
            if remain == 0:
                return 0
            fewest = math.inf
            for c in coins:
                if c <= remain:
                    fewest = min(fewest, 1 + dfs(remain - c))
            return fewest

        fewest = dfs(amount)
        return -1 if fewest == math.inf else int(fewest)

    # coinChange2DDP: the unbounded-knapsack table. dp[c][a] is the fewest
    # coins for amount a using only the first c coins: skip coin c, or use it
    # once more and stay on row c.
    # Time: O(amount × len(coins))
    # Space: O(amount × len(coins))
    def coinChange2DDP(self, coins: list[int], amount: int) -> int:
        dp = [[0] + [math.inf] * amount for _ in range(len(coins) + 1)]
        for c in range(1, len(coins) + 1):
            coin = coins[c - 1]
            for a in range(1, amount + 1):
                dp[c][a] = dp[c - 1][a]
                if a >= coin:
                    dp[c][a] = min(dp[c][a], 1 + dp[c][a - coin])
        fewest = dp[len(coins)][amount]
        return -1 if fewest == math.inf else fewest

    # coinChange1DDP: the 2-D table folded onto one row, coins in the outer
    # loop. Amounts rise within a coin's pass, so dp[a - coin] may already use
    # that coin: coins are unlimited.
    # Time: O(amount × len(coins))
    # Space: O(amount)
    def coinChange1DDP(self, coins: list[int], amount: int) -> int:
        dp = [0] + [math.inf] * amount
        for coin in coins:
            for a in range(coin, amount + 1):
                dp[a] = min(dp[a], 1 + dp[a - coin])
        return -1 if dp[amount] == math.inf else dp[amount]

    """
    518. Coin Change II => 39. Combination Sum

    Return the number of combinations that make up that amount.
    If that amount of money cannot be made up by any combination of the coins, return 0.

    Coins go in the outer loop, so each combination is counted once, in coin
    order; with amounts outside, as in 377, every ordering would count.

    Time: O(amount × len(coins))
    Space: O(amount)
    translated from go/dsa/dp/coin_change.go
    """

    def change(self, amount: int, coins: list[int]) -> int:
        dp = [1] + [0] * amount
        for coin in coins:  # coins outer → each coin considered in fixed order
            for a in range(coin, amount + 1):
                dp[a] += dp[a - coin]
        return dp[amount]

    # changeNaive: plain recursion. At each coin, either use it once more and
    # stay on it, or move past it for good. Exponential, for comparison only.
    # Time: O(2^(amount / smallest coin + len(coins)))
    # Space: O(amount / smallest coin + len(coins)) for the recursion
    def changeNaive(self, amount: int, coins: list[int]) -> int:
        def dfs(remain: int, pos: int) -> int:
            if remain == 0:
                return 1
            if remain < 0 or pos == len(coins):
                return 0
            return dfs(remain - coins[pos], pos) + dfs(remain, pos + 1)

        return dfs(amount, 0)

    # changeRecursionMemoization: the naive recursion with each (amount, coin)
    # pair's count cached. It nests one call deeper per coin used or skipped:
    # measured with a coin of 1, it reaches amount 496 on Python 3.10, where
    # the cache wrapper counts toward the limit too, and 995 on 3.12. The table
    # above covers LeetCode's 5,000.
    # Time: O(amount × len(coins))
    # Space: O(amount × len(coins)) for the cache
    def changeRecursionMemoization(self, amount: int, coins: list[int]) -> int:
        @cache
        def dfs(remain: int, pos: int) -> int:
            if remain == 0:
                return 1
            if remain < 0 or pos == len(coins):
                return 0
            return dfs(remain - coins[pos], pos) + dfs(remain, pos + 1)

        return dfs(amount, 0)

    # change2DDP: the table behind change. dp[c][a] counts the ways to make a
    # from the first c coins: those that skip coin c, plus those that use it
    # again.
    # Time: O(amount × len(coins))
    # Space: O(amount × len(coins))
    def change2DDP(self, amount: int, coins: list[int]) -> int:
        dp = [[1] + [0] * amount for _ in range(len(coins) + 1)]
        for c in range(1, len(coins) + 1):
            coin = coins[c - 1]
            for a in range(1, amount + 1):
                dp[c][a] = dp[c - 1][a] + (dp[c][a - coin] if a >= coin else 0)
        return dp[len(coins)][amount]
