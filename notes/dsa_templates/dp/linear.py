"""Linear DP: dp[i] describes a prefix (or the element at i); the transition
looks back a fixed number of steps or over all j < i."""


def decode_ways(s: str) -> int:
    """Ways to decode digits with 1..26 as letters; dp[0] = 1 (empty). 91, 639.

    >>> [decode_ways(t) for t in ["12", "226", "06", "11106", "10"]]
    [2, 3, 0, 2, 1]
    """
    prev2, prev1 = 0, 1  # dp[i-2], dp[i-1]
    for i in range(1, len(s) + 1):
        cur = prev1 if s[i - 1] != "0" else 0  # SLOT: which last steps are valid
        if i >= 2 and 10 <= int(s[i - 2 : i]) <= 26:
            cur += prev2
        prev2, prev1 = prev1, cur
    return prev1


def max_sub_array(nums: list[int]) -> int:
    """Kadane: best sum ending at i extends or restarts; answer is the max. 53, 918.

    >>> max_sub_array([-2, 1, -3, 4, -1, 2, 1, -5, 4]), max_sub_array([-1]), max_sub_array([5, 4, -1, 7, 8])
    (6, -1, 23)
    """
    ending_here = best = nums[0]
    for x in nums[1:]:
        ending_here = max(x, ending_here + x)
        best = max(best, ending_here)
    return best


def max_product(nums: list[int]) -> int:
    """Track max and min products ending at i; a negative swaps them. 152.

    >>> max_product([2, 3, -2, 4]), max_product([-2, 0, -1]), max_product([-2, 3, -4])
    (6, 0, 24)
    """
    hi = lo = best = nums[0]
    for x in nums[1:]:
        hi, lo = max(x, hi * x, lo * x), min(x, hi * x, lo * x)
        best = max(best, hi)
    return best


def word_break(s: str, words: list[str]) -> bool:
    """Bottom-up: dp[i] = s[:i] splits into words. 139, 140; top-down in ../memoization.

    >>> word_break("leetcode", ["leet", "code"]), word_break("catsandog", ["cats", "dog", "sand", "and", "cat"])
    (True, False)
    >>> word_break("a" * 300 + "b", ["a", "aa", "aaa"])
    False
    """
    vocab = set(words)
    max_len = max(map(len, vocab))
    dp = [True] + [False] * len(s)
    for i in range(1, len(s) + 1):
        dp[i] = any(dp[j] and s[j:i] in vocab for j in range(max(0, i - max_len), i))  # SLOT
    return dp[-1]
