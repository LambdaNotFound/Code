"""
LeetCode design problems: hit counter

translated from go/dsa/design/hit_count.go
"""

from collections import deque

"""
362. Design Hit Counter

Design a hit counter that records timestamps of incoming hits and efficiently queries
the number of hits within the past 5 minutes (300 seconds) using a sliding window.
Timestamps arrive in non-decreasing order.

0. Hashmap + queue
1. circular buffer

follow up: accessed by multi-thread

Time: hit O(1); getHits O(1) amortized, since each timestamp leaves the queue once
Space: O(W) for W distinct timestamps not yet evicted (at most 300 right after getHits)
translated from go/dsa/design/hit_count.go
"""


class HitCounter:
    def __init__(self):
        self.queue: deque[int] = deque()  # distinct timestamps, oldest first
        self.counts: dict[int, int] = {}  # hits at each timestamp
        self.total = 0

    def hit(self, timestamp: int) -> None:
        if timestamp not in self.counts:
            self.queue.append(timestamp)
            self.counts[timestamp] = 0
        self.counts[timestamp] += 1
        self.total += 1

    def getHits(self, timestamp: int) -> int:
        while self.queue and self.queue[0] <= timestamp - 300:
            self.total -= self.counts.pop(self.queue.popleft())
        return self.total


# CircularBufferHitCounter: one slot per second of the window, keyed by
# timestamp % 300. A slot holding an older timestamp is stale and gets reset.
# Time: hit O(1), getHits O(300)
# Space: O(300)
class CircularBufferHitCounter:
    def __init__(self):
        self.timestamps = [0] * 300
        self.counts = [0] * 300

    def hit(self, timestamp: int) -> None:
        idx = timestamp % 300
        if self.timestamps[idx] == timestamp:
            self.counts[idx] += 1
        else:
            self.timestamps[idx] = timestamp
            self.counts[idx] = 1

    def getHits(self, timestamp: int) -> int:
        return sum(count for ts, count in zip(self.timestamps, self.counts)
                   if ts > timestamp - 300)
