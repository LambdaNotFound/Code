"""
LeetCode DP problems: common subsequences, subarrays and chains

translated from go/dsa/dp/lcs.go
"""


class Solution:
    """
    1143. Longest Common Subsequence

    dp[i][j] = length of the LCS of text1[:i] and text2[:j]

    if text1[i-1] == text2[j-1]:
        dp[i][j] = dp[i-1][j-1] + 1
    else:
        dp[i][j] = max(dp[i-1][j],   # skip text1[i-1]
                       dp[i][j-1])   # skip text2[j-1]

    Time: O(m·n) Space: O(m·n)
    translated from go/dsa/dp/lcs.go
    """

    def longestCommonSubsequence(self, text1: str, text2: str) -> int:
        m, n = len(text1), len(text2)
        dp = [[0] * (n + 1) for _ in range(m + 1)]
        for i in range(1, m + 1):
            for j in range(1, n + 1):
                if text1[i - 1] == text2[j - 1]:
                    dp[i][j] = dp[i - 1][j - 1] + 1
                else:
                    dp[i][j] = max(dp[i - 1][j], dp[i][j - 1])
        return dp[m][n]

    """
    718. Maximum Length of Repeated Subarray

    The longest subarray that appears in both arrays: a longest common
    substring, not subsequence.

    dp[i][j] = length of the longest common suffix of nums1[:i] and nums2[:j]

    if nums1[i-1] == nums2[j-1]:
        dp[i][j] = dp[i-1][j-1] + 1   # extend the streak
    else:
        dp[i][j] = 0                  # streak broken: reset

    Time: O(m·n) Space: O(m·n)
    translated from go/dsa/dp/lcs.go
    """

    def findLength(self, nums1: list[int], nums2: list[int]) -> int:
        m, n = len(nums1), len(nums2)
        dp = [[0] * (n + 1) for _ in range(m + 1)]
        res = 0
        for i in range(1, m + 1):
            for j in range(1, n + 1):
                if nums1[i - 1] == nums2[j - 1]:
                    dp[i][j] = dp[i - 1][j - 1] + 1
                    res = max(res, dp[i][j])
        return res

    """
    1048. Longest String Chain

    Sort by length, so every possible predecessor of a word comes before it.
    A word's chain is one longer than the best chain ending at any word made
    by deleting one of its characters.

    Time: O(n log n + n·L²), L the longest word Space: O(n·L)
    translated from go/dsa/dp/lcs.go
    """

    def longestStrChain(self, words: list[str]) -> int:
        chain: dict[str, int] = {}  # word → longest chain ending at it
        res = 0
        for word in sorted(words, key=len):
            chain[word] = 1
            for i in range(len(word)):
                prev = word[:i] + word[i + 1 :]
                if prev in chain:
                    chain[word] = max(chain[word], chain[prev] + 1)
            res = max(res, chain[word])
        return res
