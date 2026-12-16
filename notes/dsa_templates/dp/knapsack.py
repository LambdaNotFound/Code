"""Knapsack DP: items with sizes filling a capacity; the state is dp[capacity].

    each item once (0/1)   capacity loop runs DOWN: dp[c-w] is from before this item
    any number of times    capacity loop runs UP: dp[c-w] may already include it
    count combinations     items outside, capacity inside
    count orderings        capacity outside, items inside
"""

from math import inf


def knapsack_01(weights: list[int], values: list[int], capacity: int) -> int:
    """Best value within capacity, each item at most once.

    >>> knapsack_01([1, 3, 4, 5], [1, 4, 5, 7], 7), knapsack_01([5], [10], 4)
    (9, 0)
    """
    dp = [0] * (capacity + 1)
    for w, v in zip(weights, values):
        for c in range(capacity, w - 1, -1):  # down: each item once
            dp[c] = max(dp[c], dp[c - w] + v)  # SLOT: the combine
    return dp[capacity]


def can_partition(nums: list[int]) -> bool:
    """Can a subset reach total/2? 0/1 with OR. 416, 1049.

    >>> can_partition([1, 5, 11, 5]), can_partition([1, 2, 3, 5])
    (True, False)
    """
    total = sum(nums)
    if total % 2:
        return False
    target = total // 2
    dp = [True] + [False] * target
    for v in nums:
        for s in range(target, v - 1, -1):
            dp[s] = dp[s] or dp[s - v]
    return dp[target]


def find_target_sum_ways(nums: list[int], target: int) -> int:
    """Count +/- signings reaching target = subsets summing to (total+target)/2. 494.

    >>> find_target_sum_ways([1, 1, 1, 1, 1], 3), find_target_sum_ways([1], 1), find_target_sum_ways([1], 2)
    (5, 1, 0)
    >>> find_target_sum_ways([0, 0, 1], 1), find_target_sum_ways([1, 2], -1)
    (4, 1)
    """
    total = sum(nums)
    if abs(target) > total or (total + target) % 2:
        return 0
    p = (total + target) // 2
    dp = [1] + [0] * p
    for v in nums:
        for s in range(p, v - 1, -1):
            dp[s] += dp[s - v]
    return dp[p]


def coin_change(coins: list[int], amount: int) -> int:
    """Fewest coins, each reusable: unbounded with min, capacity loop up. 322, 279.

    >>> coin_change([1, 2, 5], 11), coin_change([2], 3), coin_change([1], 0)
    (3, -1, 0)
    """
    dp: list[float] = [0] + [inf] * amount
    for a in range(1, amount + 1):
        dp[a] = min((dp[a - c] + 1 for c in coins if c <= a), default=inf)
    return -1 if dp[amount] == inf else int(dp[amount])


def count_combinations(coins: list[int], amount: int) -> int:
    """Multisets of coins summing to amount: coins outside. 518.

    >>> count_combinations([1, 2, 5], 5), count_combinations([2], 3)
    (4, 0)
    """
    dp = [1] + [0] * amount
    for c in coins:
        for a in range(c, amount + 1):  # up: coin c reusable
            dp[a] += dp[a - c]
    return dp[amount]


def count_orderings(nums: list[int], target: int) -> int:
    """Sequences summing to target, order matters: amounts outside. 377, 70.

    >>> count_orderings([1, 2, 3], 4)
    7
    """
    dp = [1] + [0] * target
    for a in range(1, target + 1):
        dp[a] = sum(dp[a - v] for v in nums if v <= a)
    return dp[target]
