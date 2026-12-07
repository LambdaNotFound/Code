"""
LeetCode DP problems: maximum subarray and product, partition equal subset
sum, and target sum

0/1 Knapsack, Unbounded Knapsack

Loop Direction   Behavior
Forward (i++)    Reuses numbers (like "unlimited" items, a.k.a. unbounded knapsack)
Backward (i--)   Uses each number once, which is what we want for 0/1 knapsack

translated from go/dsa/dp/knapsack.go
"""

from collections import Counter
from functools import cache


class Solution:
    """
    53. Maximum Subarray

    Given an integer array nums, find the subarray with the largest sum, and return its sum.

    Kadane's algorithm

    DynamicProgramming, Time: O(n), Space: O(1)
        dp[i] stores the maximum subarray ending at i
        dp[i] = max(nums[i],    ← start fresh at current element
                dp[i-1]+nums[i] ← extend previous subarray)
    translated from go/dsa/dp/knapsack.go
    """

    def maxSubArray(self, nums: list[int]) -> int:
        best = prev = nums[0]
        for num in nums[1:]:
            prev = max(num, prev + num)
            best = max(best, prev)
        return best

    # maxSubArrayAlt: Kadane's with the whole dp list kept instead of the
    # previous entry only.
    # Time: O(n)
    # Space: O(n)
    def maxSubArrayAlt(self, nums: list[int]) -> int:
        dp = [nums[0]] * len(nums)
        for i in range(1, len(nums)):
            dp[i] = max(nums[i], dp[i - 1] + nums[i])
        return max(dp)

    """
    152. Maximum Product Subarray

    DynamicProgramming, Time: O(n), Space: O(1)
        max[i] stores the maximum product subarray ending at i
        max[i] = preMax[i - 1] * nums[i] OR
                 preMin[i - 1] * nums[i] OR
                 nums[i]
    A negative number swaps the two, which is why the minimum is kept too.
    translated from go/dsa/dp/knapsack.go
    """

    def maxProduct(self, nums: list[int]) -> int:
        best = lo = hi = nums[0]
        for num in nums[1:]:
            candidates = (lo * num, hi * num, num)
            lo, hi = min(candidates), max(candidates)
            best = max(best, hi)
        return best

    """
    416. Partition Equal Subset Sum

    Given an integer array nums, return true if you can partition the
    array into two subsets such that the sum of the elements in both subsets is equal or false otherwise

    DynamicProgramming, Time: O(n * sum), Space: O(sum)
        dp[i] = "can some of the elements seen so far sum to i?"
        target = sum of the nums in the array / 2: one subset reaching it
                 leaves the rest summing to it too

        after num: dp[j] is True if dp[j] already was, or dp[j - num] was
            base case: dp[0] = True
    translated from go/dsa/dp/knapsack.go
    """

    def canPartition(self, nums: list[int]) -> bool:
        total = sum(nums)
        if total % 2:
            return False  # an odd total can't split into equal halves
        target = total // 2
        dp = [True] + [False] * target
        for num in nums:
            # downward, so each number is used at most once: dp[j - num] is
            # still the value from before this number
            for j in range(target, num - 1, -1):
                dp[j] = dp[j] or dp[j - num]
        return dp[target]

    # canPartitionMemoization: the same subset sum top-down. valid(t, i) asks
    # whether some of nums[i:] sum to t, by skipping or taking nums[i], with
    # each (t, i) cached by functools.cache. It nests at most len(nums) = 200
    # calls deep, inside Python's limit.
    # Time: O(n × sum)
    # Space: O(n × sum) for the cache
    def canPartitionMemoization(self, nums: list[int]) -> bool:
        total = sum(nums)
        if total % 2:
            return False

        @cache
        def valid(t: int, i: int) -> bool:
            if t == 0:
                return True
            if i == len(nums) or t < 0:
                return False
            return valid(t, i + 1) or valid(t - nums[i], i + 1)

        return valid(total // 2, 0)

    # canPartitionBitset: the table as one Python int. Bit s is set when some
    # subset sums to s, and shifting by num adds num to every subset at once;
    # Python's ints grow to fit, so the whole row moves in one operation.
    # Time: O(n × sum / word size)
    # Space: O(sum) bits
    def canPartitionBitset(self, nums: list[int]) -> bool:
        total = sum(nums)
        if total % 2:
            return False
        reachable = 1  # bit 0: the empty subset sums to 0
        for num in nums:
            reachable |= reachable << num
        return bool(reachable >> (total // 2) & 1)

    """
    494. Target Sum

    Given an array of integers nums and an integer target,
    return the number of ways to assign + and - signs to make the sum equal to target.

        ways[s] stores num of ways the numbers so far sum to s

    Go keeps a row of 2 × total + 1 counts, offset by total because sums go
    negative. A Counter keyed by the sum itself needs no offset and holds only
    the sums that occur.

    Time: O(n × total)
    Space: O(total)
    translated from go/dsa/dp/knapsack.go
    """

    def findTargetSumWays(self, nums: list[int], target: int) -> int:
        ways = Counter({0: 1})  # 0 sum before starting
        for num in nums:
            after: Counter[int] = Counter()
            for s, count in ways.items():
                after[s + num] += count
                after[s - num] += count  # num = 0 counts twice: +0 and -0 differ
            ways = after
        return ways[target]

    # findTargetSumWaysMemoization: the same count top-down, adding or
    # subtracting each number in turn, with each (index, sum) cached by
    # functools.cache. It nests at most len(nums) = 20 calls deep.
    # Time: O(n × total)
    # Space: O(n × total) for the cache
    def findTargetSumWaysMemoization(self, nums: list[int], target: int) -> int:
        @cache
        def dfs(idx: int, total: int) -> int:
            if idx == len(nums):
                return 1 if total == target else 0
            return dfs(idx + 1, total + nums[idx]) + dfs(idx + 1, total - nums[idx])

        return dfs(0, 0)
