"""Data-structure design: pair structures so every operation is fast. A map
plus a linked list (LRU cache), a list plus a map (O(1) random pick), and a
map of sorted histories (time-based lookup).

collections.OrderedDict is a dict backed by a doubly linked list, so the LRU
cache is a few lines. If the interviewer wants the list written out, the Go
and Rust versions show it.
"""

import random
from bisect import bisect_right
from collections import OrderedDict, defaultdict


class LRUCache:
    """Evict the least recently used key once full. 146, 460.

    >>> c = LRUCache(2)
    >>> c.put(1, 1); c.put(2, 2); c.get(1)
    1
    >>> c.put(3, 3); c.get(2)  # 3 evicted 2
    -1
    >>> c.put(4, 4); c.get(1), c.get(3), c.get(4)  # 4 evicted 1
    (-1, 3, 4)
    """

    def __init__(self, capacity: int):
        self.capacity = capacity
        self.items: OrderedDict[int, int] = OrderedDict()  # last = most recent

    def get(self, key: int) -> int:
        if key not in self.items:
            return -1
        self.items.move_to_end(key)
        return self.items[key]

    def put(self, key: int, value: int) -> None:
        self.items[key] = value
        self.items.move_to_end(key)
        if len(self.items) > self.capacity:
            self.items.popitem(last=False)  # the least recently used


class RandomizedSet:
    """Insert, remove and get_random in O(1) on average. 380, 381.

    Remove moves the last value into the hole, so the list stays dense.

    >>> s = RandomizedSet()
    >>> s.insert(1), s.remove(2), s.insert(2), s.insert(2)
    (True, False, True, False)
    >>> s.remove(1), s.get_random()
    (True, 2)
    """

    def __init__(self) -> None:
        self.vals: list[int] = []
        self.index: dict[int, int] = {}  # value -> position in vals

    def insert(self, val: int) -> bool:
        if val in self.index:
            return False
        self.index[val] = len(self.vals)
        self.vals.append(val)
        return True

    def remove(self, val: int) -> bool:
        if val not in self.index:
            return False
        i, last = self.index[val], self.vals[-1]
        self.vals[i], self.index[last] = last, i  # move the last value into the hole
        self.vals.pop()
        del self.index[val]  # after the move: val may have been the last value
        return True

    def get_random(self) -> int:
        return random.choice(self.vals)


class TimeMap:
    """The value at or before time t, per key. 981, 1146.

    Timestamps arrive increasing, so each history is sorted by appending.

    >>> m = TimeMap()
    >>> m.set("foo", "bar", 1); m.set("foo", "bar2", 4)
    >>> m.get("foo", 0), m.get("foo", 3), m.get("foo", 4), m.get("foo", 9)
    ('', 'bar', 'bar2', 'bar2')
    """

    def __init__(self) -> None:
        self.history: defaultdict[str, list[tuple[int, str]]] = defaultdict(list)

    def set(self, key: str, value: str, timestamp: int) -> None:
        self.history[key].append((timestamp, value))

    def get(self, key: str, timestamp: int) -> str:
        h = self.history.get(key, [])  # .get: don't create empty entries on reads
        i = bisect_right(h, timestamp, key=lambda e: e[0])  # first entry after t
        return h[i - 1][1] if i else ""
