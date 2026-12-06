"""
LeetCode design problems: insert, delete and get random in O(1)

translated from go/dsa/design/randomized_set.go
"""

import random

"""
380. Insert Delete GetRandom O(1)

hashmap + array: the array makes getRandom one random index, and the map
finds a value's index, so remove can move the last element into its slot
and shrink the array by one.

Time: O(1) average for each operation
Space: O(n)
translated from go/dsa/design/randomized_set.go
"""


class RandomizedSet:
    def __init__(self):
        self.array: list[int] = []
        self.indices: dict[int, int] = {}  # val → index in array

    def insert(self, val: int) -> bool:
        if val in self.indices:
            return False
        self.indices[val] = len(self.array)
        self.array.append(val)
        return True

    def remove(self, val: int) -> bool:
        idx = self.indices.pop(val, None)
        if idx is None:
            return False
        last = self.array.pop()
        if idx < len(self.array):  # val wasn't last: move the last element into its slot
            self.array[idx] = last
            self.indices[last] = idx
        return True

    def getRandom(self) -> int:
        return random.choice(self.array)


"""
381. Insert Delete GetRandom O(1) - Duplicates allowed

hashmap -> hashset + array: as in 380, but each value maps to the set of
indices holding it. When the last element is itself a copy of the value
being removed, remove that copy: moving it into another copy's slot and
then deleting that slot's index would lose a copy the array still holds.

Time: O(1) average for each operation
Space: O(n)
translated from go/dsa/design/randomized_set.go
"""


class RandomizedCollection:
    def __init__(self):
        self.array: list[int] = []
        self.indices: dict[int, set[int]] = {}

    def insert(self, val: int) -> bool:
        self.indices.setdefault(val, set()).add(len(self.array))
        self.array.append(val)
        return len(self.indices[val]) == 1

    def remove(self, val: int) -> bool:
        idxs = self.indices.get(val)
        if not idxs:
            return False

        last_pos = len(self.array) - 1
        last_val = self.array[last_pos]
        # if the last element is a copy of val, remove that copy
        idx = last_pos if last_val == val else next(iter(idxs))

        if idx != last_pos:
            self.array[idx] = last_val
            self.indices[last_val].add(idx)
            self.indices[last_val].discard(last_pos)

        idxs.discard(idx)
        if not idxs:
            del self.indices[val]
        self.array.pop()
        return True

    def getRandom(self) -> int:
        return random.choice(self.array)
