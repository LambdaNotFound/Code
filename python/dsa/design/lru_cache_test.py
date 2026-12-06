"""
Unit tests for lru_cache.py — LeetCode 146
"""

import pytest

from dsa.design.lru_cache import LRUCache, LRUCacheOrderedDict

CLASSES = [LRUCache, LRUCacheOrderedDict]


@pytest.mark.parametrize("cls", CLASSES)
@pytest.mark.parametrize("capacity, ops", [
    # same cases as Test_LRUCache in go/dsa/design/lru_cache_test.go:
    # ("put", key, value) or ("get", key, want)
    (2, [("get", 1, -1)]),                                       # miss on empty cache
    (2, [("put", 1, 10), ("get", 1, 10)]),                       # hit
    (2, [("put", 1, 10), ("get", 99, -1)]),                      # miss on absent key
    (2, [("put", 1, 10), ("put", 2, 20), ("put", 1, 100),        # update without eviction
         ("get", 1, 100), ("get", 2, 20)]),
    (2, [("put", 1, 1), ("put", 2, 2), ("put", 1, 11),           # update promotes key 1
         ("put", 3, 3), ("get", 1, 11), ("get", 2, -1), ("get", 3, 3)]),
    (3, [("put", 1, 1), ("put", 2, 2), ("get", 1, 1),            # evicts the LRU, key 1
         ("put", 3, 3), ("get", 2, 2), ("put", 4, 4),
         ("get", 1, -1), ("get", 2, 2), ("get", 3, 3), ("get", 4, 4)]),
    (1, [("put", 1, 1), ("put", 2, 2), ("get", 1, -1), ("get", 2, 2)]),
    (2, [("put", 1, 1), ("put", 2, 2), ("get", 1, 1),            # get refreshes key 1
         ("put", 3, 3), ("get", 1, 1), ("get", 2, -1), ("get", 3, 3)]),

    # LeetCode's example
    (2, [("put", 1, 1), ("put", 2, 2), ("get", 1, 1), ("put", 3, 3), ("get", 2, -1),
         ("put", 4, 4), ("get", 1, -1), ("get", 3, 3), ("get", 4, 4)]),
    # a put at capacity that updates an existing key evicts nothing
    (2, [("put", 1, 1), ("put", 2, 2), ("put", 2, 20), ("get", 1, 1), ("get", 2, 20)]),
    # the evicted slot can be filled again
    (1, [("put", 1, 1), ("put", 2, 2), ("put", 1, 3), ("get", 2, -1), ("get", 1, 3)]),
])
def test_LRUCache(cls, capacity, ops):
    cache = cls(capacity)
    for i, (action, key, arg) in enumerate(ops):
        if action == "put":
            cache.put(key, arg)
        else:
            assert cache.get(key) == arg, f"step {i}: get({key})"
