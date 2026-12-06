"""
Unit tests for time_based_kv_store.py — LeetCode 981
"""

import random

import pytest

from dsa.design.time_based_kv_store import TimeMap

METHODS = ["get", "getByUpperBound"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("sets, queries", [
    # same cases as the Test_TimeMap* and Test_GetByUpperBound tests in
    # go/dsa/design/time_based_kv_store_test.go: sets are (key, value, timestamp),
    # queries (key, timestamp, want)
    ([], [("missing", 1, "")]),
    ([("foo", "bar", 1), ("foo", "bar2", 4)],                  # LeetCode's example
     [("foo", 1, "bar"), ("foo", 3, "bar"), ("foo", 4, "bar2"), ("foo", 5, "bar2")]),
    ([("love", "high", 10), ("love", "low", 20)],
     [("love", 5, ""), ("love", 10, "high"), ("love", 15, "high"),
      ("love", 20, "low"), ("love", 25, "low")]),
    ([("k", "v1", 10), ("k", "v2", 20)], [("k", 3, "")]),

    ([("a", "x", 1), ("b", "y", 2)], [("a", 2, "x"), ("b", 1, ""), ("c", 5, "")]),  # keys stay apart
    ([("k", "v", 10_000_000)], [("k", 10_000_000, "v"), ("k", 9_999_999, "")]),
])
def test_get(method, sets, queries):
    tm = TimeMap()
    for key, value, timestamp in sets:
        tm.set(key, value, timestamp)
    for key, timestamp, want in queries:
        assert getattr(tm, method)(key, timestamp) == want, (key, timestamp)


@pytest.mark.parametrize("method", METHODS)
def test_matches_scan(method):
    rng = random.Random(981)
    tm, entries, timestamp = TimeMap(), [], 0
    for _ in range(300):
        timestamp += rng.randrange(1, 5)
        tm.set("k", str(timestamp), timestamp)
        entries.append(timestamp)
    for query in range(timestamp + 2):
        floor = max((t for t in entries if t <= query), default=None)
        want = "" if floor is None else str(floor)
        assert getattr(tm, method)("k", query) == want, query
