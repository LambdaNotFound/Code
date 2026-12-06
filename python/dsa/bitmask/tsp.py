"""
Traveling Salesman by bitmask DP; not a LeetCode problem

dp[mask][i] = the shortest path from city 0 that visits exactly the cities
in mask and ends at city i. Go builds this table in each function; here
both share _shortest_paths.

Time: O(2ⁿ·n²) Space: O(2ⁿ·n)
translated from go/dsa/bitmask/tsp.go
"""

import math


def _shortest_paths(dist: list[list[int]]) -> list[list[float]]:
    n = len(dist)
    full = 1 << n
    dp = [[math.inf] * n for _ in range(full)]
    dp[1][0] = 0  # only city 0 visited, standing at it
    for mask in range(1, full):
        for i in range(n):
            if dp[mask][i] == math.inf or not mask & (1 << i):
                continue
            for j in range(n):
                if mask & (1 << j):
                    continue  # already visited
                new_mask = mask | (1 << j)
                dp[new_mask][j] = min(dp[new_mask][j], dp[mask][i] + dist[i][j])
    return dp


def tsp_open(dist: list[list[int]]) -> int:
    """
    The open variant, a Hamiltonian path: start at city 0, visit every other
    city exactly once, and stop at the last one. The best ending city wins.

    translated from go/dsa/bitmask/tsp.go (tspOpen)
    """
    return int(min(_shortest_paths(dist)[-1]))


def tsp_closed(dist: list[list[int]]) -> int:
    """
    The closed variant, a Hamiltonian cycle and the classical TSP: the same
    path, plus the leg from its last city back to city 0.

    translated from go/dsa/bitmask/tsp.go (tspClosed)
    """
    last_row = _shortest_paths(dist)[-1]
    return int(min(cost + dist[i][0] for i, cost in enumerate(last_row)))
