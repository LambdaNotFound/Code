"""
Unit tests for bellman_ford.py — Bellman-Ford; 787's Bellman-Ford version is
tested beside the Dijkstra one in dijkstra_test.py
"""

import math
import random

import pytest

from dsa.shortest_path.bellman_ford import bellman_ford
from dsa.shortest_path.dijkstra_test import adjacency, floyd_warshall, random_edges

INF = math.inf


@pytest.mark.parametrize("graph, src, want_dist, want_cycle", [
    # single node
    ([[]], 0, [0], False),
    # 0→2 costs 5 directly; 0→1→2 costs 4 + (-3) = 1
    ([[(1, 4), (2, 5)], [(2, -3)], []], 0, [0, 4, 1], False),
    # node 2 unreachable
    ([[(1, 2)], [], [(0, 1)]], 0, [0, 2, INF], False),
    # src 2: 2→0 costs -2; 2→0→1 costs -1, beating 2→1 at 3
    ([[(1, 1)], [], [(0, -2), (1, 3)]], 2, [-2, -1, 0], False),
    # 3→2→1→0: scanning nodes 0..3, each round settles one more node,
    # so all V-1 = 3 rounds are needed
    ([[], [(0, 1)], [(1, 1)], [(2, 1)]], 3, [3, 2, 1, 0], False),
    # 1→2→1 sums to 0: not a negative cycle
    ([[(1, 1)], [(2, -1)], [(1, 1)]], 0, [0, 1, 0], False),
    # 1→2→1 sums to -1
    ([[(1, 1)], [(2, 1)], [(1, -2)]], 0, None, True),
    # 1→2→1 sums to -1, but nothing leads there from 0
    ([[], [(2, 1)], [(1, -2)]], 0, [0, INF, INF], False),
])
def test_bellman_ford(graph, src, want_dist, want_cycle):
    assert bellman_ford(graph, src) == (want_dist, want_cycle)


def test_bellman_ford_matches_floyd_warshall():
    rng = random.Random(6)
    cycles = 0
    for _ in range(600):
        n = rng.randint(1, 7)
        edges = random_edges(rng, n, rng.randint(0, n * (n - 1)), -3, 6)
        src = rng.randrange(n)
        fw = floyd_warshall(n, edges)
        want_cycle = any(fw[src][v] < INF and fw[v][v] < 0 for v in range(n))
        dist, has_cycle = bellman_ford(adjacency(n, edges), src)
        assert has_cycle == want_cycle, (edges, src)
        if want_cycle:
            cycles += 1
        else:
            assert dist == fw[src], (edges, src)
    assert cycles > 30, "too few negative cycles to test detection"


def test_bellman_ford_large_input():
    # Reweighting by potentials, w + h[u] - h[v], makes many edges negative
    # but keeps every cycle's sum, so there is no negative cycle.
    rng = random.Random(7)
    h = [rng.randint(0, 100) for _ in range(100)]
    edges = [[u, v, w + h[u] - h[v]] for u, v, w in random_edges(rng, 100, 6000, 0, 100)]
    fw = floyd_warshall(100, edges)
    for src in (0, 50):
        assert bellman_ford(adjacency(100, edges), src) == (fw[src], False)
