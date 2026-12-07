"""
LeetCode heap problems: k closest points to origin

translated from go/dsa/heap/k_closest.go
"""

import heapq


class Solution:
    """
    973. K Closest Points to Origin

    A max-heap of the k closest points so far, by squared distance (no square
    root needed to compare), negated for heapq: a new point replaces the
    farthest when it is closer. heapq.nsmallest(k, points, key=...) is the
    one-call version.

    Time: O(n log k)
    Space: O(k)
    translated from go/dsa/heap/k_closest.go
    """

    def kClosest(self, points: list[list[int]], k: int) -> list[list[int]]:
        farthest_first: list[tuple[int, int, int]] = []  # (-distance, x, y)
        for x, y in points:
            entry = (-(x * x + y * y), x, y)
            if len(farthest_first) < k:
                heapq.heappush(farthest_first, entry)
            elif entry > farthest_first[0]:  # closer than the current farthest
                heapq.heapreplace(farthest_first, entry)
        return [[x, y] for _, x, y in farthest_first]
