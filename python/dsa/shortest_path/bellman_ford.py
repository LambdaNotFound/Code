"""
Bellman-Ford, and LeetCode 787 cheapest flights within k stops solved with it

translated from go/dsa/shortest_path/bellman_ford.go
"""

import math


def bellman_ford(graph: list[list[tuple[int, int]]], src: int) -> tuple[list[float] | None, bool]:
    """
    Bellman-Ford, relax all edges V-1 times

    graph[u] lists u's edges as (v, weight). Returns (dist, False), with
    math.inf for an unreachable node, or (None, True) when a negative cycle
    is reachable from src.

    Handles negative edge weights — unlike Dijkstra which requires non-negative weights.
    Detects negative-weight cycles: if a Vth relaxation round still improves any distance,
    a negative cycle is reachable from src.

    Compared to Dijkstra:
       Dijkstra  O(E log E) time, O(V + E) space — greedy, non-negative weights only
       Bellman-Ford  O(V·E) time, O(V) space    — DP, handles negative weights + cycle detection

    When to prefer Bellman-Ford over Dijkstra:
       - Graph has negative edge weights
       - Need to detect a negative-weight cycle
       - K-step constraint (e.g. LC 787) — fix exactly K rounds of relaxation
    translated from go/dsa/shortest_path/bellman_ford.go (bellmanFord)
    """
    n = len(graph)
    dist = [math.inf] * n
    dist[src] = 0

    # Relax all edges V-1 times.
    # After round i, dist[v] holds the shortest path using at most i+1 edges.
    for _ in range(n - 1):
        updated = False
        for node in range(n):
            if dist[node] == math.inf:
                continue  # unreachable: nothing to relax from
            for nei, weight in graph[node]:
                if dist[node] + weight < dist[nei]:
                    dist[nei] = dist[node] + weight
                    updated = True
        if not updated:
            break  # early exit: stable — no further improvement possible

    # Vth round: if any distance still improves, a negative cycle is reachable.
    for node in range(n):
        if dist[node] == math.inf:
            continue
        for nei, weight in graph[node]:
            if dist[node] + weight < dist[nei]:
                return None, True

    return dist, False


class Solution:
    """
    787. Cheapest Flights Within K Stops — Bellman-Ford variant

    Run exactly K+1 relaxation rounds (src counts as 0 stops, so K stops = K+1 edges).
    Snapshot the previous round's dist before each pass so updates within a single round
    don't chain — this enforces the "at most one new edge per round" invariant.

    Time:  O(K · E)   — K+1 rounds, each scanning all E edges
    Space: O(V)       — dist + one snapshot copy
    translated from go/dsa/shortest_path/bellman_ford.go
    """

    def findCheapestPriceBellmanFord(self, n: int, flights: list[list[int]], src: int, dst: int, k: int) -> int:
        dist = [math.inf] * n
        dist[src] = 0

        for _ in range(k + 1):
            prev = dist[:]  # snapshot: only extend paths found in prior rounds
            for frm, to, price in flights:
                if prev[frm] + price < dist[to]:
                    dist[to] = prev[frm] + price

        return -1 if dist[dst] == math.inf else dist[dst]
