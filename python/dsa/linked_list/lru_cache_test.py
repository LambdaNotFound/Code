"""
Unit tests for lru_cache.py — LeetCode 146
"""

import random

import pytest

from dsa.linked_list.lru_cache import LRUCache


@pytest.mark.parametrize("capacity, ops, want", [
    # same cases as Test_LRUCache in go/dsa/linked_list/lru_cache_test.go;
    # ("put", key, value) returns nothing, ("get", key) the value or -1
    (2, [("get", 1)], [-1]),
    (2, [("put", 1, 10), ("get", 1)], [None, 10]),
    (2, [("put", 1, 1), ("put", 2, 2), ("put", 3, 3), ("get", 1), ("get", 2), ("get", 3)],
     [None, None, None, -1, 2, 3]),
    (2, [("put", 1, 1), ("put", 2, 2), ("get", 1), ("put", 3, 3), ("get", 1), ("get", 2), ("get", 3)],
     [None, None, 1, None, 1, -1, 3]),
    (2, [("put", 1, 1), ("put", 1, 100), ("get", 1)], [None, None, 100]),
    (1, [("put", 1, 1), ("put", 2, 2), ("get", 1), ("get", 2)], [None, None, -1, 2]),
    (2, [("put", 1, 1), ("put", 2, 2), ("get", 1), ("put", 3, 3), ("get", 2), ("put", 4, 4),
         ("get", 1), ("get", 3), ("get", 4)],
     [None, None, 1, None, -1, None, -1, 3, 4]),
])
def test_lru_cache(capacity, ops, want):
    cache = LRUCache(capacity)
    assert [getattr(cache, op)(*args) for op, *args in ops] == want


def test_lru_cache_matches_model():
    # the model keeps keys in a list, least recently used first
    rng = random.Random(146)
    for _ in range(200):
        capacity = rng.randint(1, 4)
        cache, order, vals = LRUCache(capacity), [], {}
        for _ in range(100):
            key = rng.randint(0, 5)
            if rng.random() < 0.5:
                want = vals.get(key, -1)
                if key in vals:
                    order.remove(key)
                    order.append(key)
                assert cache.get(key) == want
            else:
                value = rng.randint(0, 99)
                cache.put(key, value)
                vals[key] = value
                if key in order:
                    order.remove(key)
                order.append(key)
                if len(order) > capacity:
                    del vals[order.pop(0)]


def test_lru_cache_largest_input():
    # LeetCode's limits: capacity 3000, keys up to 10⁴, 2 × 10⁵ calls.
    # 10⁵ puts of key i % 10001 leave the last 3000 puts, i from 97000:
    # keys 6991 to 9990, each holding 90009 + key
    cache = LRUCache(3000)
    for i in range(100_000):
        cache.put(i % 10_001, i)
    for i in range(100_000):
        key = i % 10_001
        assert cache.get(key) == (90_009 + key if 6_991 <= key <= 9_990 else -1)
