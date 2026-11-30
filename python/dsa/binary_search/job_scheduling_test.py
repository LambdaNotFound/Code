"""
Unit tests for job_scheduling.py — LeetCode 1235: Maximum Profit in Job Scheduling
"""

import pytest

from dsa.binary_search.job_scheduling import Solution


@pytest.mark.parametrize("method", ["jobScheduling", "jobSchedulingTopDown"])
@pytest.mark.parametrize("start, end, profit, want", [
    # same cases as Test_jobScheduling in go/dsa/binary_search/job_scheduling_test.go
    ([1, 2, 3, 3],    [3, 4, 5, 6],     [50, 10, 40, 70],      120),
    ([1, 2, 3, 4, 6], [3, 5, 10, 6, 9], [20, 20, 100, 70, 60], 150),
    ([1, 1, 1],       [2, 3, 4],        [5, 6, 4],             6),
    ([1],             [5],              [100],                 100),
    ([1, 3, 5],       [3, 5, 7],        [10, 20, 30],          60),
    ([5, 1, 3],       [7, 3, 5],        [30, 10, 20],          60),  # unsorted
    ([1, 1, 1],       [4, 4, 4],        [10, 30, 20],          30),
])
def test_jobScheduling(method, start, end, profit, want):
    assert getattr(Solution(), method)(start, end, profit) == want


def test_jobScheduling_largest_input():
    n = 50_000  # back to back, so every job is taken
    assert Solution().jobScheduling(list(range(n)), list(range(1, n + 1)), [1] * n) == n
