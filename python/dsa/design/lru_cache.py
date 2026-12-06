"""
LeetCode design problems: LRU cache

translated from go/dsa/design/lru_cache.go
"""

from collections import OrderedDict

"""
146. LRU Cache

hashmap + doubly linked list, most recently used first
    dummy nodes at head and tail, so _prepend() and _remove() never check for None
    the least recently used node is always tail.prev

Time: O(1) average for get and put
Space: O(capacity)
translated from go/dsa/design/lru_cache.go
"""


class _Node:
    __slots__ = ("key", "val", "prev", "next")

    def __init__(self, key: int = 0, val: int = 0) -> None:
        self.key = key
        self.val = val
        self.prev: _Node | None = None
        self.next: _Node | None = None


class LRUCache:
    def __init__(self, capacity: int):
        self.capacity = capacity
        self.cache: dict[int, _Node] = {}
        self.head, self.tail = _Node(), _Node()  # dummyHead & dummyTail
        self.head.next, self.tail.prev = self.tail, self.head

    def get(self, key: int) -> int:
        node = self.cache.get(key)
        if node is None:
            return -1
        self._remove(node)
        self._prepend(node)
        return node.val

    def put(self, key: int, value: int) -> None:
        node = self.cache.get(key)
        if node is not None:
            node.val = value
            self._remove(node)
            self._prepend(node)
            return

        node = _Node(key, value)
        self.cache[key] = node
        self._prepend(node)
        if len(self.cache) > self.capacity:
            lru = self.tail.prev  # tail <- dummyTail
            self._remove(lru)
            del self.cache[lru.key]

    def _remove(self, node: _Node) -> None:
        node.prev.next, node.next.prev = node.next, node.prev

    def _prepend(self, node: _Node) -> None:
        node.prev, node.next = self.head, self.head.next  # dummyHead -> node -> old first
        self.head.next.prev = node
        self.head.next = node


# LRUCacheOrderedDict: the standard library's OrderedDict is already a hash map
# over a doubly linked list; move_to_end and popitem(last=False) do the work.
class LRUCacheOrderedDict:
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
