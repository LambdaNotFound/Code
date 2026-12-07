"""
LeetCode DP problems: wildcard matching

translated from go/dsa/dp/wildcard_matching.go
"""


class Solution:
    """
    44. Wildcard Matching

    Given an input string (s) and a pattern (p), implement wildcard pattern matching with support for '?' and '*' where:

    '?' Matches any single character.
    '*' Matches any sequence of characters (including the empty sequence).
    The matching should cover the entire input string (not partial).

    State: dp[i][j] = s[:i] matches p[:j]

    Transitions:
      p[j-1] == '*' → dp[i][j-1] (star matches empty) or dp[i-1][j] (star
                      consumes s[i-1] and stays, to consume more)
      p[j-1] == '?' or p[j-1] == s[i-1] → dp[i-1][j-1]
    Base: dp[0][0] = True; dp[0][j] = True only if p[:j] is all *s.

    Time: O(m × n)
    Space: O(m × n); a rolling row would make it O(n)
    translated from go/dsa/dp/wildcard_matching.go
    """

    def isMatch(self, s: str, p: str) -> bool:
        m, n = len(s), len(p)
        dp = [[False] * (n + 1) for _ in range(m + 1)]
        dp[0][0] = True
        for j in range(1, n + 1):
            if p[j - 1] == "*":
                dp[0][j] = dp[0][j - 1]
        for i in range(1, m + 1):
            for j in range(1, n + 1):
                if p[j - 1] == "*":
                    dp[i][j] = dp[i][j - 1] or dp[i - 1][j]
                elif p[j - 1] in ("?", s[i - 1]):
                    dp[i][j] = dp[i - 1][j - 1]
        return dp[m][n]
