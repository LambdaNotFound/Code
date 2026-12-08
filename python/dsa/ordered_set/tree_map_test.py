"""
Unit tests for tree_map.py — TreeMap and LeetCode 1438
"""

import random

import pytest

from dsa.ordered_set.tree_map import Solution, TreeMap


def tree_map_with(*keys):
    tm = TreeMap()
    for k in keys:
        tm.put(k, 0)
    return tm


@pytest.mark.parametrize("puts, want_keys", [
    # same cases as Test_TreeMap_Put in go/dsa/ordered_set/tree_map_test.go
    ([(5, 10)], [5]),
    ([(1, 1), (3, 3), (5, 5)], [1, 3, 5]),
    ([(5, 5), (1, 1), (3, 3)], [1, 3, 5]),
    ([(2, 10), (4, 20), (2, 99)], [2, 4]),
    ([(3, 0), (-1, 0), (0, 0)], [-1, 0, 3]),
])
def test_tree_map_put(puts, want_keys):
    tm = TreeMap()
    for k, v in puts:
        tm.put(k, v)
    assert tm.keys == want_keys


def test_tree_map_put_updates_value():
    tm = TreeMap()
    tm.put(5, 10)
    tm.put(5, 99)
    assert tm.values[5] == 99
    assert tm.keys == [5]


@pytest.mark.parametrize("keys, query, want", [
    # same cases as Test_TreeMap_Floor in go/dsa/ordered_set/tree_map_test.go
    ((1, 3, 5), 3, 3),
    ((1, 3, 5), 4, 3),
    ((1, 3, 5), 10, 5),
    ((1, 3, 5), 0, None),
    ((), 5, None),
    ((2, 4, 6), 2, 2),
])
def test_tree_map_floor(keys, query, want):
    assert tree_map_with(*keys).floor(query) == want


@pytest.mark.parametrize("keys, query, want", [
    # same cases as Test_TreeMap_Ceil in go/dsa/ordered_set/tree_map_test.go
    ((1, 3, 5), 3, 3),
    ((1, 3, 5), 4, 5),
    ((1, 3, 5), 0, 1),
    ((1, 3, 5), 6, None),
    ((), 5, None),
    ((2, 4, 6), 6, 6),
])
def test_tree_map_ceil(keys, query, want):
    assert tree_map_with(*keys).ceil(query) == want


def test_tree_map_matches_scan():
    rng = random.Random(1438)
    for _ in range(200):
        keys = [rng.randint(-10, 10) for _ in range(rng.randint(0, 14))]
        tm = tree_map_with(*keys)
        for q in range(-12, 13):
            assert tm.floor(q) == max((k for k in keys if k <= q), default=None), (keys, q)
            assert tm.ceil(q) == min((k for k in keys if k >= q), default=None), (keys, q)


@pytest.mark.parametrize("nums, limit, want", [
    # same cases as Test_longestSubarray in go/dsa/ordered_set/tree_map_test.go
    ([8, 2, 4, 7], 4, 2),
    ([10, 1, 2, 4, 7, 2], 5, 4),
    ([4, 2, 2, 2, 4, 4, 2, 2], 0, 3),
    ([5], 0, 1),
    ([3, 3, 3, 3], 0, 4),
    ([1, 2, 3, 4, 5], 4, 5),
    ([1, 2, 1], 0, 1),
    ([1, 100, 50, 75], 99, 4),
])
def test_longest_subarray(nums, limit, want):
    assert Solution().longestSubarray(nums, limit) == want


def longest_by_starts(nums, limit):
    """Every start, extended while the subarray's max - min stays within the limit."""
    best = 0
    for i in range(len(nums)):
        low = high = nums[i]
        for j in range(i, len(nums)):
            low, high = min(low, nums[j]), max(high, nums[j])
            if high - low > limit:
                break
            best = max(best, j - i + 1)
    return best


def test_longest_subarray_matches_starts():
    rng = random.Random(14380)
    for _ in range(500):
        nums = [rng.randint(1, 6) for _ in range(rng.randint(1, 30))]  # values repeat, so counts matter
        limit = rng.randint(0, 5)
        assert Solution().longestSubarray(nums, limit) == longest_by_starts(nums, limit), (nums, limit)


def test_longest_subarray_largest_inputs():
    # LeetCode's 10⁵ values
    assert Solution().longestSubarray([10**9] * 100_000, 0) == 100_000
    # the worst case: every value is new and goes in at the list's front,
    # n²/2 element moves, so this uses 2·10⁴ values as Go's test does
    assert Solution().longestSubarray(list(range(20_000, 0, -1)), 10**9) == 20_000
