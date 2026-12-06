"""
Unit tests for tsp.py — Traveling Salesman, open and closed
"""

import pytest

from dsa.bitmask.tsp import tsp_closed, tsp_open

FOUR = [
    [0, 10, 15, 20],
    [10, 0, 35, 25],
    [15, 35, 0, 30],
    [20, 25, 30, 0],
]
ASYMMETRIC = [
    [0, 1, 100],
    [100, 0, 1],
    [1, 100, 0],
]


@pytest.mark.parametrize("dist, want", [
    # same cases as Test_tspOpen in go/dsa/bitmask/tsp_test.go
    ([[0]],                              0),
    ([[0, 3], [3, 0]],                   3),
    ([[0, 1, 4], [1, 0, 2], [4, 2, 0]],  3),   # 0 → 1 → 2
    (FOUR,                               65),  # 0 → 1 → 3 → 2; from city 2 it could be 50
    (ASYMMETRIC,                         2),   # 0 → 1 → 2
])
def test_tsp_open(dist, want):
    assert tsp_open(dist) == want


@pytest.mark.parametrize("dist, want", [
    # same cases as Test_tspClosed in go/dsa/bitmask/tsp_test.go
    ([[0]],                              0),
    ([[0, 3], [3, 0]],                   6),
    ([[0, 1, 4], [1, 0, 2], [4, 2, 0]],  7),
    (FOUR,                               80),  # 0 → 1 → 3 → 2 → 0
    (ASYMMETRIC,                         3),   # 0 → 1 → 2 → 0
])
def test_tsp_closed(dist, want):
    assert tsp_closed(dist) == want


def test_tsp_closed_same_from_any_start():
    # a cycle has no start: relabeling the cities so another one is city 0
    # gives the same answer
    for start in range(4):
        order = [(start + k) % 4 for k in range(4)]
        relabeled = [[FOUR[a][b] for b in order] for a in order]
        assert tsp_closed(relabeled) == 80
