"""
LeetCode DP problems: house robber I and II

translated from go/dsa/dp/house_robber.go
"""


class Solution:
    """
    198. House Robber

    Adjacent houses can't both be robbed. Return the most money you can rob.

    dp[i] is the most from houses 0..i: skip house i and keep dp[i-1], or rob
    it and add dp[i-2]. Each step reads only the last two entries, so tuple
    assignment rolls them forward in place of Go's dp slice.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/dp/house_robber.go
    """

    def rob(self, nums: list[int]) -> int:
        prev, best = 0, 0  # dp[i-2] and dp[i-1]
        for num in nums:
            prev, best = best, max(best, prev + num)
        return best

    """
    213. House Robber II

    All houses at this place are arranged in a circle.

    The first and last houses are now adjacent, so at most one of them is
    robbed: the answer is the better of 198 on the houses without the last and
    198 on the houses without the first. LeetCode names this method rob too;
    it takes Go's name, robII, to share a class with 198.

    Time: O(n)
    Space: O(n) for the slices
    translated from go/dsa/dp/house_robber.go
    """

    def robII(self, nums: list[int]) -> int:
        if len(nums) == 1:
            return nums[0]
        return max(self.rob(nums[:-1]), self.rob(nums[1:]))
