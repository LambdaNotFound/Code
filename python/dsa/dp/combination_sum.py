"""
LeetCode DP problems: combination sum I and IV

translated from go/dsa/dp/combination_sum.go
"""

from functools import cache


class Solution:
    """
    39. Combination Sum

    Given an array of distinct integers candidates and a target integer target,
    return a list of all unique combinations of candidates where the chosen numbers sum to target.

    dp[amount] holds every combination that sums to amount. Candidates go in
    the outer loop, so each combination is built in candidate order and no two
    orderings of the same numbers are both counted. combo + [candidate] makes
    a new list, so combinations never share one.

    Time: O(candidates × target × C × L) and Space: O(target × C × L), where C
    is the most combinations one amount has and L the longest combination
    translated from go/dsa/dp/combination_sum.go
    """

    def combinationSum(self, candidates: list[int], target: int) -> list[list[int]]:
        dp: list[list[list[int]]] = [[] for _ in range(target + 1)]
        dp[0] = [[]]  # one way to sum to 0: the empty combination
        for candidate in candidates:
            for amount in range(candidate, target + 1):  # rising: a candidate can repeat
                dp[amount] += [combo + [candidate] for combo in dp[amount - candidate]]
        return dp[target]

    """
    377. Combination Sum IV <- permutations

    Given an array of distinct integers nums and a target integer target,
    return the number of possible combinations that add up to target.
    Different orders count as different combinations.

    dp[amount] = sum of dp[amount - num] over the nums that fit

    Amounts go in the outer loop, so every number can come last in a sequence
    summing to amount: that counts orderings. Python's ints don't overflow, so
    the amounts that never feed into target may grow large without harm.

    Time: O(target × len(nums))
    Space: O(target)
    translated from go/dsa/dp/combination_sum.go
    """

    def combinationSum4(self, nums: list[int], target: int) -> int:
        dp = [1] + [0] * target  # one way to sum to 0: pick nothing
        for amount in range(1, target + 1):
            dp[amount] = sum(dp[amount - num] for num in nums if num <= amount)
        return dp[target]

    # combinationSum4Memoization: the same count top-down, functools.cache
    # standing in for Go's memo slice. It only visits the amounts reachable
    # from target. Each call nests one deeper per number taken. Python stops
    # at 1,000 nested calls, and on 3.10 the cache wrapper counts as one too:
    # measured with nums = [1], it reaches target 496 on 3.10 and 995 on 3.12.
    # The table above covers LeetCode's 1,000.
    # Time: O(target × len(nums))
    # Space: O(target) for the cache and the recursion
    def combinationSum4Memoization(self, nums: list[int], target: int) -> int:
        @cache
        def dfs(remaining: int) -> int:
            if remaining == 0:
                return 1
            count = 0
            for num in nums:
                if num <= remaining:
                    count += dfs(remaining - num)
            return count

        return dfs(target)
