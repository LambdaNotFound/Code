"""
LeetCode design problems: first unique number

translated from go/dsa/design/linked_hashmap.go
"""

from collections import OrderedDict
import threading

"""
1429. First Unique Number
You have a queue of integers, you need to retrieve the first unique integer in the queue.
Implement the FirstUnique class:

FirstUnique(nums) — initializes the object with the numbers in the queue
showFirstUnique() — returns the value of the first unique integer, or -1 if none exists
add(value) — inserts value into the queue

HashMap    → O(1) key lookup
LinkedList → maintains insertion order

Go builds this linked hash map by hand; Python's OrderedDict is one already,
a dict over a doubly linked list in insertion order. Go guards it with a
sync.RWMutex; the standard library has no read-write lock, so a plain Lock
serializes readers too.

Time: constructor O(n); add, showFirstUnique O(1)
Space: O(distinct values), since freq remembers every value ever added
translated from go/dsa/design/linked_hashmap.go
"""


class FirstUnique:
    def __init__(self, nums: list[int]):
        self.freq: dict[int, int] = {}  # num → count
        self.uniques: OrderedDict[int, None] = OrderedDict()  # unique values, arrival order
        self.lock = threading.Lock()
        for num in nums:
            self.add(num)

    def showFirstUnique(self) -> int:
        with self.lock:
            return next(iter(self.uniques), -1)

    def add(self, value: int) -> None:
        with self.lock:
            count = self.freq.get(value, 0) + 1
            self.freq[value] = count
            if count == 1:
                self.uniques[value] = None  # first occurrence — append
            elif count == 2:
                del self.uniques[value]  # became duplicate — remove
            # count > 2: already removed, nothing to do
