"""Bitmask DP: subsets as integers. DP over subsets ending at a node
(traveling salesman), DP over subsets that fill groups, and enumerating the
submasks of a mask. They fit when n is at most about 20.

Lines marked SLOT change from problem to problem. 2^n · n² at n = 16 is
~16M interpreted steps, which is borderline in Python. Keep the inner loop
lean, or use functools.cache on (mask, last) and visit only reachable states.
"""

from collections.abc import Iterator
from math import inf


def shortest_tour(dist: list[list[int]]) -> int:
    """Shortest route from city 0 through every city and back. 943, 1125, 847.

    dp[mask][last]: cheapest visit of exactly mask, ending at last.

    >>> shortest_tour([[0, 10, 15, 20], [10, 0, 35, 25], [15, 35, 0, 30], [20, 25, 30, 0]])
    80
    """
    n = len(dist)
    full = (1 << n) - 1
    dp = [[inf] * n for _ in range(1 << n)]
    dp[1][0] = 0  # SLOT: start states
    for mask in range(1, full + 1):
        for last in range(n):
            cost = dp[mask][last]
            if not mask >> last & 1 or cost == inf:
                continue
            for nxt in range(n):
                if mask >> nxt & 1:
                    continue
                nm = mask | 1 << nxt
                dp[nm][nxt] = min(dp[nm][nxt], cost + dist[last][nxt])  # SLOT: transition cost
    return int(min(dp[full][last] + dist[last][0] for last in range(n)))  # SLOT: close the tour


def can_partition_k_subsets(nums: list[int], k: int) -> bool:
    """Whether nums splits into k equal-sum groups. 698, 473.

    dp[mask]: fill of the current group after using mask, or -1.

    >>> can_partition_k_subsets([4, 3, 2, 3, 5, 2, 1], 4), can_partition_k_subsets([1, 2, 3, 4], 3)
    (True, False)
    """
    total = sum(nums)
    if total % k:
        return False
    target, n = total // k, len(nums)
    dp = [-1] * (1 << n)
    dp[0] = 0
    for mask in range(1 << n):
        if dp[mask] < 0:
            continue
        for i, v in enumerate(nums):
            nxt = mask | 1 << i
            if not mask >> i & 1 and dp[nxt] < 0 and dp[mask] + v <= target:  # SLOT: may i join?
                dp[nxt] = (dp[mask] + v) % target  # a full group wraps to 0
    return dp[-1] == 0


def submasks(mask: int) -> Iterator[int]:
    """Every non-empty submask of mask, largest first; O(3^n) over all masks.

    >>> [f"{s:04b}" for s in submasks(0b1011)]
    ['1011', '1010', '1001', '1000', '0011', '0010', '0001']
    """
    sub = mask
    while sub:
        yield sub
        sub = (sub - 1) & mask
