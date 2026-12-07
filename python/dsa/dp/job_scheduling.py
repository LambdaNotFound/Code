"""
LeetCode DP problems: maximum profit in job scheduling

translated from go/dsa/dp/job_scheduling.go
"""

from bisect import bisect_left
from functools import cache


class Solution:
    """
    1235. Maximum Profit in Job Scheduling

    We have n jobs, where every job is scheduled to be done from startTime[i] to endTime[i],
    obtaining a profit of profit[i].

    You're given the startTime, endTime and profit arrays, return the maximum profit you can take
    such that there are no two jobs in the subset with overlapping time range.

    Sort the jobs by start time. dp[i] is the most profit from jobs i.. onward:
    skip job i (dp[i+1]), or take it and continue at the first job that starts
    when it ends or later. sorted(zip(...)) builds the jobs, and bisect_left on
    the start times finds that next job.

    1. DP, bottom-up approach
    2. DFS w/ memo, top-down approach

    Time: O(n log n)
    Space: O(n)
    translated from go/dsa/dp/job_scheduling.go
    """

    def jobScheduling(self, startTime: list[int], endTime: list[int], profit: list[int]) -> int:
        jobs = sorted(zip(startTime, endTime, profit))
        starts = [start for start, _, _ in jobs]
        dp = [0] * (len(jobs) + 1)  # dp[len(jobs)] = 0: no jobs left
        for i in range(len(jobs) - 1, -1, -1):
            _, end, gain = jobs[i]
            take = gain + dp[bisect_left(starts, end, lo=i + 1)]
            dp[i] = max(take, dp[i + 1])
        return dp[0]

    # jobSchedulingMemoization: the same choice top-down, take job pos or skip
    # it, with each position's best cached by functools.cache. Skipping nests
    # one call deeper per job. Python stops at 1,000 nested calls, and on 3.10
    # the cache wrapper counts as one too: measured on back-to-back jobs, it
    # reaches 496 jobs on 3.10 and 995 on 3.12. The table above covers
    # LeetCode's 5 × 10⁴.
    # Time: O(n log n)
    # Space: O(n) for the cache and the recursion
    def jobSchedulingMemoization(self, startTime: list[int], endTime: list[int], profit: list[int]) -> int:
        jobs = sorted(zip(startTime, endTime, profit))
        starts = [start for start, _, _ in jobs]

        @cache
        def dfs(pos: int) -> int:
            if pos == len(jobs):
                return 0
            _, end, gain = jobs[pos]
            take = gain + dfs(bisect_left(starts, end, lo=pos + 1))
            return max(take, dfs(pos + 1))

        return dfs(0)
