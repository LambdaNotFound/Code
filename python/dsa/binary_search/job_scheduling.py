from bisect import bisect_left, bisect_right
from functools import cache


class Solution:
    """
    1235. Maximum Profit in Job Scheduling

    Sort the jobs by end time. dp[i] is the best profit from the first i jobs,
    so dp[0] = 0 covers having no earlier job:

    dp[i + 1] = max(dp[i], dp[number of jobs that end by jobs[i].start] + jobs[i].profit)

    top-down DFS needs start-time order, bottom-up DP needs end-time order.

    Time: O(n log n) Space: O(n)
    translated from go/dsa/binary_search/job_scheduling.go
    """

    def jobScheduling(
        self, startTime: list[int], endTime: list[int], profit: list[int]
    ) -> int:
        jobs = sorted(zip(endTime, startTime, profit))  # tuples sort by end first
        ends = [end for end, _, _ in jobs]

        dp = [0]
        for _, start, gain in jobs:
            # every job found here ends by this one's start, so it comes earlier
            dp.append(max(dp[-1], dp[bisect_right(ends, start)] + gain))
        return dp[-1]

    # Top-down: take this job and continue from the next one that starts at or
    # after its end, or skip it. @cache is the memo. The recursion goes one
    # call deeper per job, so CPython's default limit of about 1,000 calls is
    # too low for large inputs; use the version above for those.
    def jobSchedulingTopDown(
        self, startTime: list[int], endTime: list[int], profit: list[int]
    ) -> int:
        jobs = sorted(zip(startTime, endTime, profit))
        starts = [start for start, _, _ in jobs]

        @cache
        def dfs(pos: int) -> int:
            if pos == len(jobs):
                return 0
            _, end, gain = jobs[pos]
            include = gain + dfs(bisect_left(starts, end))
            exclude = dfs(pos + 1)
            return max(include, exclude)

        return dfs(0)
