"""
LeetCode linked list problems: LRU cache

translated from go/dsa/linked_list/lru_cache.go
"""

from collections import OrderedDict

"""
146. LRU Cache

Go's container/list with a map of element handles is, in Python, an
OrderedDict: a hash map whose keys sit on a doubly linked list.
move_to_end makes a key the most recently used, and popitem(last=False)
drops the least recently used, both O(1). design/lru_cache.py writes the
doubly linked list by hand.

Time: O(1) average for get and put
Space: O(capacity)
translated from go/dsa/linked_list/lru_cache.go
"""


class LRUCache:
    def __init__(self, capacity: int):
        self.capacity = capacity
        self.cache: OrderedDict[int, int] = OrderedDict()  # least recently used first

    def get(self, key: int) -> int:
        if key not in self.cache:
            return -1
        self.cache.move_to_end(key)
        return self.cache[key]

    def put(self, key: int, value: int) -> None:
        self.cache[key] = value
        self.cache.move_to_end(key)
        if len(self.cache) > self.capacity:
            self.cache.popitem(last=False)
