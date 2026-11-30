"""
bisect_right(a, x) returns the first index whose value is > x:
    len(a) when no value is > x
    0 when every value is > x
"""

import bisect
import math


def min_sensor_range(crossings: list[int], towers: list[int]) -> int:
    """
    Detection towers stand at various locations along a border, and every
    sensor detects up to the same fixed range. Given the positions of the
    towers and the border crossings, return the minimum range that covers
    every crossing.

    1 2 3 4 6 10 12 - Border Crossings
    1     4 6       - Towers
    Output: 6

    The infinities stand in for a missing tower on either side, so every
    crossing has two neighbors and needs no bounds check.

    Time: O((C + T) log T) Space: O(T)
    translated from go/dsa/binary_search/sensor_coverage.go
    """
    positions = [-math.inf, *sorted(towers), math.inf]

    def nearest(crossing: int) -> int:
        i = bisect.bisect_right(positions, crossing)
        return min(positions[i] - crossing, crossing - positions[i - 1])

    return max(nearest(crossing) for crossing in crossings)


class Solution(object):
    """
    475. Heaters

    """

    @staticmethod
    def findRadius(houses, heaters):
        heaters.sort()

        max_min_dist = 0
        for house in houses:
            # sort.Search with house < heaters[i] = first index > house = bisect_right
            right_idx = bisect.bisect_right(heaters, house)
            left_idx = right_idx - 1

            min_dist = float("inf")
            if right_idx < len(heaters):
                min_dist = min(min_dist, heaters[right_idx] - house)
            if left_idx >= 0:
                min_dist = min(min_dist, house - heaters[left_idx])

            max_min_dist = max(max_min_dist, min_dist)

        return max_min_dist
