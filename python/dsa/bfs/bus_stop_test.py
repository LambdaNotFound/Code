"""
Unit tests for bus_stop.py — LeetCode 815: Bus Routes
"""

import pytest

from dsa.bfs.bus_stop import Solution

METHODS = ["numBusesToDestination", "numBusesToDestinationClaude"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("routes, source, target, want", [
    # same cases as Test_numBusesToDestination in go/dsa/bfs/bus_stop_test.go
    ([[1, 2, 7], [3, 6, 7]],           1,  6,  2),
    ([[7, 12], [4, 5, 15], [6]],       15, 12, -1),
    ([[1, 2, 3]],                      1,  1,  0),
    ([[1, 2, 3, 4]],                   1,  4,  1),
    ([[1, 2], [2, 3]],                 1,  3,  2),
    ([[1, 2], [2, 3], [3, 4]],         1,  4,  3),
    # stop numbers that are also route indexes
    ([[0, 1], [1, 2], [2, 3], [3, 4]], 0,  4,  4),
    ([[1, 2]],                         5,  5,  0),   # on no route
    ([[1, 2, 3]],                      1,  5,  -1),

    ([[1, 2, 3]],                      5,  1,  -1),  # source on no route
])
def test_numBusesToDestination(method, routes, source, target, want):
    assert getattr(Solution(), method)(routes, source, target) == want
