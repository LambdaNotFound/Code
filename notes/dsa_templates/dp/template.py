"""Bottom-up dynamic programming, one template per state shape: linear,
unbounded knapsack (minimize and count), 0/1 knapsack, two sequences,
intervals, and longest increasing subsequence.

Each fixes the state, the base case, the transition, and an iteration order
that computes every state before anything reads it. Top-down memoization is
in ../memoization. Lines marked SLOT change from problem to problem.
"""

from bisect import bisect_left
from math import inf


def rob(nums: list[int]) -> int:
    """Most money from non-adjacent houses. 198, 213, 70, 91, 746, 740.

    dp[i] = max(dp[i-1], dp[i-2] + nums[i]); two variables replace the table.

    >>> rob([2, 7, 9, 3, 1]), rob([])
    (12, 0)
    """
    prev2 = prev1 = 0  # dp[i-2], dp[i-1]
    for v in nums:
        prev2, prev1 = prev1, max(prev1, prev2 + v)  # SLOT: the transition
    return prev1


def coin_change(coins: list[int], amount: int) -> int:
    """Fewest coins summing to amount, else -1; coins reusable. 322, 279.

    >>> coin_change([1, 2, 5], 11), coin_change([2], 3), coin_change([1], 0)
    (3, -1, 0)
    """
    dp = [0] + [inf] * amount
    for a in range(1, amount + 1):
        dp[a] = min((dp[a - c] + 1 for c in coins if c <= a), default=inf)  # SLOT: the transition
    return -1 if dp[amount] == inf else int(dp[amount])


def count_combinations(coins: list[int], amount: int) -> int:
    """Multisets of coins summing to amount. Coins outside: combinations. 518, 377.

    >>> count_combinations([1, 2, 5], 5)
    4
    """
    dp = [1] + [0] * amount
    for c in coins:  # SLOT: coins outside -> combinations, amounts outside -> orderings
        for a in range(c, amount + 1):
            dp[a] += dp[a - c]
    return dp[amount]


def can_partition(nums: list[int]) -> bool:
    """Two equal-sum halves? 0/1 knapsack, capacity loop downward. 416, 494.

    >>> can_partition([1, 5, 11, 5]), can_partition([1, 2, 3, 5])
    (True, False)
    """
    total = sum(nums)
    if total % 2:
        return False
    target = total // 2
    dp = [True] + [False] * target
    for v in nums:
        for s in range(target, v - 1, -1):  # downward: each item once
            dp[s] = dp[s] or dp[s - v]  # SLOT: the transition
    return dp[target]


def longest_common_subsequence(a: str, b: str) -> int:
    """LCS length; dp[i][j] covers a[:i] and b[:j]. 1143, 72, 583, 97, 44, 718.

    >>> longest_common_subsequence("abcde", "ace"), longest_common_subsequence("abc", "def")
    (3, 0)
    """
    dp = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]  # not [[0]*m]*n: rows would alias
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            if a[i - 1] == b[j - 1]:  # SLOT: the cell rule
                dp[i][j] = dp[i - 1][j - 1] + 1
            else:
                dp[i][j] = max(dp[i - 1][j], dp[i][j - 1])
    return dp[-1][-1]


def count_substrings(s: str) -> int:
    """Palindromic substrings; interval DP with i running downward. 647, 5, 516.

    >>> count_substrings("abc"), count_substrings("aaa")
    (3, 6)
    """
    n = len(s)
    dp = [[False] * n for _ in range(n)]
    count = 0
    for i in range(n - 1, -1, -1):
        for j in range(i, n):
            dp[i][j] = s[i] == s[j] and (j - i < 2 or dp[i + 1][j - 1])  # SLOT: the interval rule
            count += dp[i][j]
    return count


def length_of_lis(nums: list[int]) -> int:
    """Longest strictly increasing subsequence, O(n log n). 300, 354.

    tails[k]: smallest tail of an increasing subsequence of length k + 1.

    >>> length_of_lis([10, 9, 2, 5, 3, 7, 101, 18]), length_of_lis([7, 7, 7])
    (4, 1)
    """
    tails: list[int] = []
    for v in nums:
        i = bisect_left(tails, v)  # SLOT: bisect_right for non-decreasing
        if i == len(tails):
            tails.append(v)
        else:
            tails[i] = v
    return len(tails)
