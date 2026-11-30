"""
Unit tests for sensor_coverage.py — LeetCode 475: Heaters, and the minimum
sensor range
"""

import pytest

from dsa.binary_search.sensor_coverage import Solution, min_sensor_range


@pytest.mark.parametrize("houses, heaters, want", [
    # LC example 1: one heater in the middle
    ([1, 2, 3],         [2],        1),

    # LC example 2: heaters at both ends
    ([1, 2, 3, 4],      [1, 4],     1),

    # LC example 3: only one heater, far from the last house
    ([1, 5],            [2],        3),

    # house sits exactly on a heater
    ([1],               [1],        0),

    # all houses cluster around a single heater
    ([1, 2, 3],         [2],        1),

    # heater to the right of all houses: farthest house (1) is 9 away
    ([1, 2, 3],         [10],       9),

    # heater to the left of all houses: farthest house (7) is 6 away
    ([5, 6, 7],         [1],        6),

    # multiple heaters: each house is at most 1 away from heater 2 or 6
    ([1, 3, 5, 7],      [2, 6],     1),

    # heaters unsorted in input: must still produce correct result
    ([1, 2, 3, 4],      [4, 1],     1),

    # single house, multiple heaters
    ([5],               [1, 3, 7],  2),

    # the rest of Test_findRadius in go/dsa/binary_search/sensor_coverage_test.go
    ([5],               [5],        0),
    ([1],               [10],       9),
    ([3, 7, 10],        [1],        9),
    ([1, 4, 8],         [10],       9),
    ([4, 1, 3],         [7, 2],     2),
])
def test_findRadius(houses, heaters, want):
    assert Solution.findRadius(houses, heaters) == want
    assert Solution().findRadius(houses, heaters) == want  # how LeetCode calls it


@pytest.mark.parametrize("crossings, towers, want", [
    # same cases as Test_minSensorRange in go/dsa/binary_search/sensor_coverage_test.go
    ([1, 2, 3, 4, 6, 10, 12], [1, 4, 6], 6),
    ([1, 2, 3, 4, 5],         [3],       2),
    ([1, 3, 5, 7],            [2, 6],    1),
    ([5],                     [5],       0),
    ([1, 10],                 [5],       5),
    ([1, 5, 10],              [1, 10],   4),
    ([10],                    [1],       9),
    ([12, 1, 6, 4, 10, 2, 3], [6, 1, 4], 6),
    ([1, 4, 6],               [1, 4, 6], 0),
    ([7],                     [3],       4),
])
def test_min_sensor_range(crossings, towers, want):
    original = list(towers)
    assert min_sensor_range(crossings, towers) == want
    assert towers == original  # sorted() copies, so the caller's list is unchanged
