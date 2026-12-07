"""
LeetCode DP problems: decode ways

translated from go/dsa/dp/decode_ways.go
"""

from functools import cache


class Solution:
    """
    91. Decode Ways

    dp[i] is the number of decode ways for string of length == i
    goal: dp[len(s)]

    dp[i] = dp[i-1] if one digit > 0 + dp[i-2] if two digit >= 10 && <= 26

    A chained comparison, 10 <= int(s[i-2:i]) <= 26, reads the two-digit code;
    "06" is 6, so a leading zero fails it.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/dp/decode_ways.go
    """

    def numDecodings(self, s: str) -> int:
        dp = [0] * (len(s) + 1)
        dp[0] = 1
        dp[1] = 1 if s[0] != "0" else 0
        for i in range(2, len(s) + 1):
            if s[i - 1] != "0":
                dp[i] += dp[i - 1]
            if 10 <= int(s[i - 2:i]) <= 26:
                dp[i] += dp[i - 2]
        return dp[len(s)]

    # numDecodingsNaive: the recursion top-down, without a cache. Every
    # position is decoded again for each way of reaching it, so the work grows
    # like Fibonacci: in Go, 18 ms for thirty 1s and 2.3 s for forty, where
    # LeetCode allows 100. For comparison only.
    # Time: O(2^n)
    # Space: O(n) for the recursion
    def numDecodingsNaive(self, s: str) -> int:
        def dfs(pos: int) -> int:
            if pos == len(s):
                return 1
            ways = 0
            if s[pos] != "0":
                ways += dfs(pos + 1)
            if pos + 2 <= len(s) and 10 <= int(s[pos:pos + 2]) <= 26:
                ways += dfs(pos + 2)
            return ways

        return dfs(0)

    # numDecodingsTopDownMemo: the naive recursion with each position's count
    # cached by functools.cache, so each position is decoded once. It nests at
    # most len(s) = 100 calls deep, well inside Python's limit.
    # Time: O(n)
    # Space: O(n) for the cache and the recursion
    def numDecodingsTopDownMemo(self, s: str) -> int:
        @cache
        def dfs(pos: int) -> int:
            if pos == len(s):
                return 1
            ways = 0
            if s[pos] != "0":
                ways += dfs(pos + 1)
            if pos + 2 <= len(s) and 10 <= int(s[pos:pos + 2]) <= 26:
                ways += dfs(pos + 2)
            return ways

        return dfs(0)
