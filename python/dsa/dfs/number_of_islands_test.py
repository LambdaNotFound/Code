"""
Unit tests for number_of_islands.py — LeetCode 200
"""

import pytest

from dsa.dfs.number_of_islands import Solution

METHODS = ["numIslandsDFS", "numIslandsBFS", "numIslandsUF"]


def grid_of(*rows: str) -> list[list[str]]:
    return [list(row) for row in rows]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("grid, want", [
    # same cases as Test_numIslandsAllImpl in go/dsa/dfs/number_of_islands_test.go
    (grid_of("11110", "11010", "11000", "00000"), 1),  # LeetCode 1
    (grid_of("11000", "11000", "00100", "00011"), 3),  # LeetCode 2
    (grid_of("00", "00"), 0),
    (grid_of("11", "11"), 1),
    (grid_of("10", "01"), 2),                          # diagonals don't connect
    (grid_of("1"), 1),
    (grid_of("0"), 0),
    (grid_of("101", "010", "101"), 5),
    (grid_of("11111", "00001", "11111", "10000", "11111"), 1),  # a snake
    (grid_of("111", "101", "111"), 1),                 # a ring around a lake
    (grid_of("1001", "0000", "1001"), 4),
])
def test_numIslands(method, grid, want):
    # each method sinks the islands it finds, so each gets its own copy, as
    # Go's test does with utils.DeepCopyMatrix
    assert getattr(Solution(), method)([row[:] for row in grid]) == want


@pytest.mark.parametrize("method", METHODS)
def test_numIslands_one_island_at_leetcodes_limit(method):
    # 300 × 300 of land is one island of 90,000 cells: a recursive DFS would
    # pass Python's default recursion limit long before the end
    grid = [["1"] * 300 for _ in range(300)]
    assert getattr(Solution(), method)(grid) == 1


@pytest.mark.parametrize("method", METHODS)
def test_numIslands_stripes(method):
    grid = [["1" if r % 2 == 0 else "0"] * 40 for r in range(40)]  # 20 horizontal stripes
    assert getattr(Solution(), method)(grid) == 20
