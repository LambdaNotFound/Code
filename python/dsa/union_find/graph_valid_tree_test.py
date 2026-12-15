"""
Unit tests for graph_valid_tree.py — LeetCode 261
"""

import random

import pytest

from dsa.union_find.graph_valid_tree import Solution
from dsa.union_find.union_find_test import components_brute, random_graph

METHODS = ["validTree", "validTreeDFS", "validTreeBFS"]


def valid_tree_brute(n: int, edges: list[list[int]]) -> bool:
    """A tree has n-1 edges and one component."""
    return len(edges) == n - 1 and components_brute(n, edges) == 1


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("n, edges, want", [
    # same cases as Test_validTree in go/dsa/union_find/graph_valid_tree_test.go
    (5, [[0, 1], [0, 2], [0, 3], [1, 4]], True),
    (5, [[0, 1], [1, 2], [2, 3], [1, 3], [1, 4]], False),
    (1, [], True),
    (2, [[0, 1]], True),
    (2, [], False),
    (3, [[0, 1], [1, 2], [2, 0]], False),
    (4, [[0, 1], [2, 3]], False),
    (4, [[0, 1], [1, 2], [2, 3]], True),
    (5, [[0, 1], [0, 2], [0, 3], [0, 4]], True),
    (3, [[1, 0], [2, 0]], True),
    (4, [[0, 1], [1, 2], [2, 0]], False),  # n-1 edges, but a cycle and an isolated node
])
def test_validTree(method, n, edges, want):
    assert getattr(Solution(), method)(n, edges) is want


def test_validTree_matches_brute():
    rng = random.Random(6)
    sol = Solution()
    outcomes = {True: 0, False: 0}
    for _ in range(3000):
        n = rng.randint(1, 8)
        edges = random_graph(rng, n, max(n - 2 + rng.randrange(3), 0))  # around n-1
        want = valid_tree_brute(n, edges)
        outcomes[want] += 1
        for method in METHODS:
            assert getattr(sol, method)(n, edges) is want, (method, n, edges)
    assert min(outcomes.values()) > 300


def test_validTree_large_inputs():
    rng = random.Random(7)
    sol = Solution()
    # LeetCode's limits: n = 2000, up to 5000 edges. The ring through nodes
    # 1..1999 has n-1 edges but closes a cycle and leaves node 0 alone.
    path = [[i - 1, i] for i in range(1, 2000)]
    ring = path[1:] + [[1999, 1]]
    edges = random_graph(rng, 2000, 5000)
    for method in ["validTree", "validTreeBFS"]:
        assert getattr(sol, method)(2000, path)
        assert not getattr(sol, method)(2000, ring)
        assert not getattr(sol, method)(2000, edges)
    # the DFS version recurses once per node of a path; Python stops near
    # 1000 calls, so it gets a 300-node path
    assert sol.validTreeDFS(300, [[i - 1, i] for i in range(1, 300)])
    assert not sol.validTreeDFS(2000, edges)
