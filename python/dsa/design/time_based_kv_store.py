"""
LeetCode design problems: time-based key-value store

translated from go/dsa/design/time_based_kv_store.go
"""

from bisect import bisect_right

"""
981. Time Based Key-Value Store

Implement the TimeMap class:

TimeMap() Initializes the object of the data structure.
void set(String key, String value, int timestamp) Stores the key
key with the value value at the given time timestamp.

String get(String key, int timestamp) Returns a value such that
set was called previously, with timestamp_prev <= timestamp.
If there are multiple such values, it returns the value associated with
the largest timestamp_prev. If there are no values, it returns "".

set is called with strictly increasing timestamps, so each key's entries are
sorted; get binary-searches for the first entry past timestamp (the upper
bound) and returns the one before it.

Time: set O(1) amortized, get O(log k) for k entries under the key
Space: O(total sets)
translated from go/dsa/design/time_based_kv_store.go
"""


class TimeMap:
    def __init__(self):
        self.store: dict[str, list[tuple[int, str]]] = {}  # key → (timestamp, value)

    def set(self, key: str, value: str, timestamp: int) -> None:
        self.store.setdefault(key, []).append((timestamp, value))

    def get(self, key: str, timestamp: int) -> str:
        entries = self.store.get(key, [])
        left, right = 0, len(entries)
        while left < right:
            mid = (left + right) // 2
            if timestamp < entries[mid][0]:
                right = mid
            else:
                left = mid + 1
        # left is now the insertion point — the answer is at left-1
        return entries[left - 1][1] if left else ""

    # getByUpperBound: the same upper bound with bisect_right, the counterpart
    # of Go's sort.Search with a strict > comparison.
    def getByUpperBound(self, key: str, timestamp: int) -> str:
        entries = self.store.get(key, [])
        index = bisect_right(entries, timestamp, key=lambda entry: entry[0])
        return entries[index - 1][1] if index else ""
