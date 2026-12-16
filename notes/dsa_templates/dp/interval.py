"""Interval DP: dp[i][j] over s[i..j], built from shorter intervals inside it.
Iterate i downward and j upward, or by length. Some problems peel the ends
(palindromes); others try every split point k (burst balloons).
"""


def count_substrings(s: str) -> int:
    """Palindromic substrings: ends match and the inside is a palindrome. 647, 5.

    >>> count_substrings("abc"), count_substrings("aaa")
    (3, 6)
    """
    n = len(s)
    pal = [[False] * n for _ in range(n)]
    count = 0
    for i in range(n - 1, -1, -1):
        for j in range(i, n):
            pal[i][j] = s[i] == s[j] and (j - i < 2 or pal[i + 1][j - 1])  # SLOT: interval rule
            count += pal[i][j]
    return count


def longest_palindrome_subseq(s: str) -> int:
    """Matching ends add 2 to the inside; otherwise drop one end. 516, 1312.

    >>> longest_palindrome_subseq("bbbab"), longest_palindrome_subseq("cbbd"), longest_palindrome_subseq("a")
    (4, 2, 1)
    """
    n = len(s)
    dp = [[0] * n for _ in range(n)]
    for i in range(n - 1, -1, -1):
        dp[i][i] = 1
        for j in range(i + 1, n):
            if s[i] == s[j]:
                dp[i][j] = dp[i + 1][j - 1] + 2
            else:
                dp[i][j] = max(dp[i + 1][j], dp[i][j - 1])
    return dp[0][n - 1]


def max_coins(nums: list[int]) -> int:
    """Burst balloons: k is the LAST burst in the open interval (l, r). 312, 1039.

    >>> max_coins([3, 1, 5, 8]), max_coins([1, 5])
    (167, 10)
    """
    v = [1, *nums, 1]
    n = len(v)
    dp = [[0] * n for _ in range(n)]
    for length in range(2, n):
        for left in range(n - length):
            right = left + length
            dp[left][right] = max(  # SLOT: the split and its cost
                dp[left][k] + dp[k][right] + v[left] * v[k] * v[right] for k in range(left + 1, right)
            )
    return dp[0][n - 1]
