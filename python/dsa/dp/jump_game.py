"""
LeetCode DP problems: jump game I and II

translated from go/dsa/dp/jump_game.go
"""


class Solution:
    """
    55. Jump Game

    You are given an integer array nums. You are initially positioned at the
    array's first index, and each element represents your maximum jump length
    at that position. Return true if you can reach the last index.

    table[i] is whether index i can be reached. Walk forward from each
    reachable index, marking every index its jump covers, and stop at the first
    index nothing reaches. A slice assignment marks a whole jump at once.

    Time: O(n × max jump), O(n²) at worst
    Space: O(n)
    translated from go/dsa/dp/jump_game.go
    """

    def canJump(self, nums: list[int]) -> bool:
        n = len(nums)
        table = [False] * n
        table[0] = True
        for i in range(n):
            if not table[i]:
                break
            end = min(i + nums[i], n - 1)
            table[i + 1:end + 1] = [True] * (end - i)
        return table[-1]

    # canJumpGreedy: the reachable indices always form a prefix, so the table
    # collapses to its end, max_reach. Index i is reachable while
    # i <= max_reach, and it stretches max_reach to i + nums[i].
    # Time: O(n)
    # Space: O(1)
    def canJumpGreedy(self, nums: list[int]) -> bool:
        max_reach = 0
        for i, num in enumerate(nums):
            if i > max_reach:
                return False
            max_reach = max(max_reach, i + num)
        return True

    """
    45. Jump Game II

    Return the minimum number of jumps to reach the last index; the test cases
    guarantee that it can be reached.

    dp[i] is the fewest jumps that reach index i. Each index relaxes every
    index its jump covers. No path needs n jumps, so n stands in for
    "not reached yet" and keeps dp in ints.

    Time: O(n × max jump), O(n²) at worst: about 10⁷ steps at LeetCode's
    limits, which takes seconds in Python
    Space: O(n)
    translated from go/dsa/dp/jump_game.go
    """

    def jump(self, nums: list[int]) -> int:
        n = len(nums)
        dp = [n] * n
        dp[0] = 0
        for i in range(n):
            for j in range(i + 1, min(i + nums[i], n - 1) + 1):
                dp[j] = min(dp[j], dp[i] + 1)
        return dp[-1]
