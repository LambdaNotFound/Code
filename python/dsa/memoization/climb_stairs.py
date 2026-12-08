"""
LeetCode memoization problems: climbing stairs

translated from go/dsa/memoization/climb_stairs.go
"""

from functools import cache


class Solution:
    """
    70. Climbing Stairs

    You climb n steps, 1 or 2 at a time. The last move starts from step n-1 or
    from step n-2, so ways(n) = ways(n-1) + ways(n-2), with ways(0) = ways(1) = 1:
    the Fibonacci numbers. Recursing on that directly solves the same
    subproblems exponentially often; functools.cache keeps each ways(k) the
    first time it is solved. The cache belongs to this call's inner function,
    so it is freed when the call returns.

    Time: O(n)
    Space: O(n) for the cache and the call stack
    translated from go/dsa/memoization/climb_stairs.go
    """

    def climbStairs(self, n: int) -> int:
        @cache
        def ways(steps: int) -> int:
            return 1 if steps <= 1 else ways(steps - 1) + ways(steps - 2)

        return ways(n)

    # climbStairsNaive recurses on the recurrence with no cache, so every
    # branch that reaches ways(k) solves it again: 2·ways(n) - 1 calls in all,
    # about 3.7 × 10⁹ at n = 45, hours in Python.
    # Time: O(φⁿ), φ ≈ 1.618
    # Space: O(n) for the call stack
    def climbStairsNaive(self, n: int) -> int:
        return 1 if n <= 1 else self.climbStairsNaive(n - 1) + self.climbStairsNaive(n - 2)

    # climbStairsBottomUp fills the table from the base cases up, the order the
    # cached version's calls finish in, with no recursion.
    # Time: O(n)
    # Space: O(n)
    def climbStairsBottomUp(self, n: int) -> int:
        ways = [1] * (n + 1)  # ways[0] and ways[1] are 1; the rest are overwritten
        for i in range(2, n + 1):
            ways[i] = ways[i - 1] + ways[i - 2]
        return ways[n]

    # climbStairsTwoVars keeps only the last two table entries, all that each
    # step reads.
    # Time: O(n)
    # Space: O(1)
    def climbStairsTwoVars(self, n: int) -> int:
        prev, cur = 1, 1  # ways(0), ways(1)
        for _ in range(n - 1):
            prev, cur = cur, prev + cur
        return cur
