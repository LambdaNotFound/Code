class Solution:
    """
    5. Longest Palindromic Substring

    Given a string s, find the longest palindromic substring in s. You may assume that the maximum length of s is 1000.

    DynamicProgramming, Time: O(n^2), Space: O(n^2)
        dp[i][j] stores if substring from i to j is palindrome, s[i, j]
        dp[i][j] == true if (s[i] == s[j] AND (j - i + 1 <= 2 OR dp[i + 1][j - 1] == true)
                                               a, aa, aba        substring[i+1, j-1] is a palindrome
    translated from go/dsa/dp/palindrome.go
    """
    def longestPalindrome(self, s: str) -> str:
        n = len(s)
        start, length = 0, 1
        dp = [[False] * n for _ in range(n)]

        for j in range(n):
            for i in range(j + 1):
                dp[i][j] = s[i] == s[j] and (j - i + 1 <= 2 or dp[i + 1][j - 1])

                if dp[i][j] and length < j - i + 1:
                    start, length = i, j - i + 1

        return s[start:start + length]

    # Optimize space complexity, Space: O(n)
    # dp[i] holds row i of the table for the column j - 1 until it is
    # overwritten for column j; i runs upward, so dp[i + 1] is still j - 1's
    #    ->
    #  |           [ i ][ j ]
    #  v [i+1][j-1]
    def longestPalindromeOptimized(self, s: str) -> str:
        n = len(s)
        start, length = 0, 1
        dp = [False] * n

        for j in range(n):
            for i in range(j + 1):
                dp[i] = s[i] == s[j] and (j - i + 1 <= 2 or dp[i + 1])

                if dp[i] and length < j - i + 1:
                    start, length = i, j - i + 1

        return s[start:start + length]

    """
    647. Palindromic Substrings

    Given a string s, return the number of palindromic substrings in it.

    The same table as 5: dp[left][right] is whether s[left..right] is a
    palindrome, and every True entry counts once.

    Time: O(n²)
    Space: O(n²)
    translated from go/dsa/dp/palindrome.go
    """

    def countSubstrings(self, s: str) -> int:
        n = len(s)
        dp = [[False] * n for _ in range(n)]
        count = 0
        for right in range(n):
            for left in range(right + 1):
                # one or two characters need only matching ends
                if s[left] == s[right] and (right - left + 1 <= 2 or dp[left + 1][right - 1]):
                    dp[left][right] = True
                    count += 1
        return count
