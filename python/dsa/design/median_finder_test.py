"""
Unit tests for median_finder.py — LeetCode 295
"""

import random
import statistics

import pytest

from dsa.design.median_finder import MedianFinder


@pytest.mark.parametrize("nums, medians", [
    # same cases as Test_MedianFinder in go/dsa/design/median_finder_test.go:
    # findMedian after each addNum
    ([1, 2, 3],              [1, 1.5, 2]),
    ([7],                    [7]),
    ([5, 4, 3, 2, 1],        [5, 4.5, 4, 3.5, 3]),
    ([-1, -2, -3, -4],       [-1, -1.5, -2, -2.5]),
    ([2, 2, 2, 1, 3],        [2, 2, 2, 2, 2]),
    ([10, -10, 20, -20, 0],  [10, 0, 10, 0, 0]),
    ([1, 4],                 [1, 2.5]),
    ([-100_000, 100_000],    [-100_000, 0]),
])
def test_findMedian(nums, medians):
    mf = MedianFinder()
    for i, num in enumerate(nums):
        mf.addNum(num)
        assert mf.findMedian() == medians[i], nums[: i + 1]


def test_matches_statistics_median():
    # as Test_MedianFinder_matchesSort: every prefix of a random stream
    rng = random.Random(295)
    mf, seen = MedianFinder(), []
    for _ in range(1000):
        num = rng.randrange(-100, 101)
        mf.addNum(num)
        seen.append(num)
        assert mf.findMedian() == statistics.median(seen), len(seen)
