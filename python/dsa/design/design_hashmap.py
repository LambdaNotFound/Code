"""
LeetCode design problems: hash set and hash map

translated from go/dsa/design/design_hashmap.go
"""

"""
705. Design HashSet

Separate chaining: 1009 buckets (a prime), each a list of keys.

Time: O(1 + n/1009) average for each operation
Space: O(1009 + n)
translated from go/dsa/design/design_hashmap.go
"""


class MyHashSet:
    NUM_BUCKETS = 1009  # a prime

    def __init__(self):
        self.buckets: list[list[int]] = [[] for _ in range(self.NUM_BUCKETS)]

    def add(self, key: int) -> None:
        bucket = self.buckets[key % self.NUM_BUCKETS]
        if key not in bucket:  # no duplicates in a set
            bucket.append(key)

    def remove(self, key: int) -> None:
        bucket = self.buckets[key % self.NUM_BUCKETS]
        if key in bucket:
            bucket.remove(key)

    def contains(self, key: int) -> bool:
        return key in self.buckets[key % self.NUM_BUCKETS]


"""
706. Design HashMap

Separate chaining as in 705, with [key, value] entries in each bucket.

Time: O(1 + n/1009) average for each operation
Space: O(1009 + n)
translated from go/dsa/design/design_hashmap.go
"""


class MyHashMap:
    NUM_BUCKETS = 1009  # a prime

    def __init__(self):
        self.buckets: list[list[list[int]]] = [[] for _ in range(self.NUM_BUCKETS)]

    def put(self, key: int, value: int) -> None:
        bucket = self.buckets[key % self.NUM_BUCKETS]
        for entry in bucket:
            if entry[0] == key:  # key exists: update in place, don't append a duplicate
                entry[1] = value
                return
        bucket.append([key, value])

    def get(self, key: int) -> int:
        for k, v in self.buckets[key % self.NUM_BUCKETS]:
            if k == key:
                return v
        return -1

    def remove(self, key: int) -> None:
        bucket = self.buckets[key % self.NUM_BUCKETS]
        for i, entry in enumerate(bucket):
            if entry[0] == key:
                del bucket[i]
                return
