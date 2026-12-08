"""
Unit tests for math.py — LeetCode 1884, 1828
"""

import random

import pytest

from dsa.math.math import Solution

COUNT_METHODS = ["countPoints", "countPointsSorted"]


@pytest.mark.parametrize("n, want", [
    # same cases as Test_twoEggDrop in go/dsa/math/math_test.go
    (1, 1), (2, 2), (3, 2), (4, 3), (6, 3), (7, 4), (10, 4), (14, 5), (100, 14),
    (1000, 45),  # 44·45/2 = 990 < 1000 <= 45·46/2 = 1035
])
def test_two_egg_drop(n, want):
    assert Solution().twoEggDrop(n) == want


def test_two_egg_drop_matches_minimax():
    # drops[k] is the fewest drops that always find the critical floor among k
    # floors: try every first floor f; a break leaves f-1 floors for egg 2
    # alone, one drop each, and no break leaves k-f floors and both eggs
    max_n = 1000  # LeetCode's limit
    drops = [0] * (max_n + 1)
    for k in range(1, max_n + 1):
        drops[k] = min(1 + max(f - 1, drops[k - f]) for f in range(1, k + 1))
    assert [Solution().twoEggDrop(n) for n in range(1, max_n + 1)] == drops[1:]


@pytest.mark.parametrize("method", COUNT_METHODS)
@pytest.mark.parametrize("points, queries, want", [
    # same cases as Test_countPoints in go/dsa/math/math_test.go
    ([[1, 3], [3, 3], [5, 3], [2, 2]], [[2, 3, 1], [4, 3, 1], [1, 1, 2]], [3, 2, 2]),
    ([[1, 1], [2, 2], [3, 3], [4, 4], [5, 5]], [[1, 2, 2], [2, 2, 2], [4, 3, 2], [4, 3, 3]],
     [2, 3, 2, 4]),
    ([[1, 0]], [[0, 0, 1]], [1]),  # on the boundary
    ([[5, 5]], [[0, 0, 3]], [0]),
    ([[0, 0]], [[0, 0, 0]], [1]),
    ([[10, 10], [20, 20]], [[0, 0, 5]], [0]),
    ([[2, 5], [8, 5], [5, 5], [5, 5], [1, 5], [9, 5]], [[5, 5, 3]], [4]),  # strip edges, duplicates
])
def test_count_points(method, points, queries, want):
    assert getattr(Solution(), method)(points, queries) == want


def test_count_points_sorted_matches_brute_force():
    rng = random.Random(1828)

    def random_input(num_points, num_queries, max_coord, max_radius):
        points = [[rng.randint(0, max_coord), rng.randint(0, max_coord)] for _ in range(num_points)]
        queries = [[rng.randint(0, max_coord), rng.randint(0, max_coord), rng.randint(1, max_radius)]
                   for _ in range(num_queries)]
        return points, queries

    # small coordinates, so points repeat and land on circles and strip edges
    for _ in range(300):
        points, queries = random_input(rng.randint(1, 20), rng.randint(1, 20), 10, 5)
        before = [point[:] for point in points]
        assert Solution().countPointsSorted(points, queries) == Solution().countPoints(points, queries)
        assert points == before, "countPointsSorted reordered its input"

    # LeetCode's limits: 500 points, 500 circles, coordinates and radii up to 500
    points, queries = random_input(500, 500, 500, 500)
    assert Solution().countPointsSorted(points, queries) == Solution().countPoints(points, queries)
