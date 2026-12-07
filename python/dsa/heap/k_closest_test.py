"""
Unit tests for k_closest.py — LeetCode 973
"""

import random

import pytest

from dsa.heap.k_closest import Solution


@pytest.mark.parametrize("points, k, want", [
    # same cases as Test_kClosest in go/dsa/heap/heap_test.go
    ([[1, 3], [-2, 2]],          1, [[-2, 2]]),
    ([[3, 3], [5, -1], [-2, 4]], 2, [[3, 3], [-2, 4]]),
    ([[2, 2], [1, 1], [0, 0]],   3, [[2, 2], [1, 1], [0, 0]]),
    ([[10, 10]],                 1, [[10, 10]]),
    ([[0, 0], [1, 1]],           1, [[0, 0]]),
    ([[-1, -1], [5, 5], [2, 2]], 1, [[-1, -1]]),
])
def test_k_closest(points, k, want):
    assert sorted(Solution().kClosest(points, k)) == sorted(want)  # any order


def test_k_closest_matches_sorting():
    # ties at the kth distance make several answers right, so compare distances
    rng = random.Random(973)
    for _ in range(200):
        points = [[rng.randint(-5, 5), rng.randint(-5, 5)] for _ in range(rng.randint(1, 10))]
        k = rng.randint(1, len(points))
        distances = sorted(x * x + y * y for x, y in points)
        got = sorted(x * x + y * y for x, y in Solution().kClosest(points, k))
        assert got == distances[:k], (points, k)
