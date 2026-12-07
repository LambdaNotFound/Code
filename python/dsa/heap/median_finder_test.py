"""
Unit tests for median_finder.py — LeetCode 295
"""

import random
import statistics

import pytest

from dsa.heap.median_finder import MedianFinder


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_MedianFinder in go/dsa/heap/heap_test.go: the median after each addNum
    ([1],          [1]),
    ([1, 2],       [1, 1.5]),
    ([1, 2, 3],    [1, 1.5, 2]),
    ([1, 2, 3, 4], [1, 1.5, 2, 2.5]),
    ([4, 3, 2, 1], [4, 3.5, 3, 2.5]),
    ([2, 2, 2, 2], [2, 2, 2, 2]),
])
def test_median_finder(nums, want):
    finder = MedianFinder()
    got = []
    for num in nums:
        finder.addNum(num)
        got.append(finder.findMedian())
    assert got == want


def test_median_finder_matches_statistics():
    rng = random.Random(295)
    for _ in range(50):
        finder, seen = MedianFinder(), []
        for _ in range(rng.randint(1, 30)):
            num = rng.randint(-10, 10)
            finder.addNum(num)
            seen.append(num)
            assert finder.findMedian() == statistics.median(seen), seen


def test_median_finder_largest_input():
    # LeetCode's 5 × 10⁴ calls, in rising order
    finder = MedianFinder()
    for num in range(50_000):
        finder.addNum(num)
    assert finder.findMedian() == 24_999.5
