"""
Unit tests for job_scheduling.py — LeetCode 1235
"""

import itertools
import random

import pytest

from dsa.dp.job_scheduling import Solution

METHODS = ["jobScheduling", "jobSchedulingMemoization"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("start, end, profit, want", [
    # same cases as Test_jobScheduling in go/dsa/dp/job_scheduling_test.go
    ([1, 2, 3, 3],    [3, 4, 5, 6],     [50, 10, 40, 70],       120),
    ([1, 2, 3, 4, 6], [3, 5, 10, 6, 9], [20, 20, 100, 70, 60],  150),
    ([1, 1, 1],       [2, 3, 4],        [5, 6, 4],              6),
    ([5],             [10],             [42],                   42),
    ([1, 3, 5],       [3, 5, 7],        [10, 20, 30],           60),  # back to back: take all
    ([1, 1, 1],       [10, 10, 10],     [5, 15, 8],             15),
])
def test_job_scheduling(method, start, end, profit, want):
    assert getattr(Solution(), method)(start, end, profit) == want


def test_job_scheduling_matches_brute_force():
    # every subset of jobs with no two overlapping; a job may start as another ends
    rng = random.Random(1235)
    for _ in range(200):
        n = rng.randint(1, 9)
        start = [rng.randint(1, 10) for _ in range(n)]
        end = [s + rng.randint(1, 5) for s in start]
        profit = [rng.randint(1, 20) for _ in range(n)]
        best = 0
        for size in range(1, n + 1):
            for chosen in itertools.combinations(range(n), size):
                if all(end[i] <= start[j] or end[j] <= start[i] for i, j in itertools.combinations(chosen, 2)):
                    best = max(best, sum(profit[i] for i in chosen))
        for method in METHODS:
            assert getattr(Solution(), method)(start, end, profit) == best, (method, start, end, profit)


def test_job_scheduling_largest_input():
    # LeetCode's most jobs, 5 × 10⁴: back-to-back jobs of profit 1 beat one
    # long job that overlaps them all. The memoized version is capped by
    # Python's recursion limit and stays out.
    n = 50_000
    start = list(range(1, n)) + [1]
    end = list(range(2, n + 1)) + [n + 1]
    profit = [1] * (n - 1) + [n - 2]
    assert Solution().jobScheduling(start, end, profit) == n - 1


def test_job_scheduling_memoization_depth():
    # skipping nests one call deeper per job: 300 back-to-back jobs stay
    # inside Python 3.10's measured limit of 496
    n = 300
    assert Solution().jobSchedulingMemoization(list(range(n)), list(range(1, n + 1)), [1] * n) == n
