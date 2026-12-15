"""
Unit tests for find_min_height_trees.py — LeetCode 310
"""

import random
from collections import deque

import pytest

from dsa.topological_sort.find_min_height_trees import Solution

METHODS = ["findMinHeightTrees", "findMinHeightTreesTwoPassBFS"]


def min_height_roots_brute(n: int, edges: list[list[int]]) -> list[int]:
    """Root the tree at every node in turn, measure its height by BFS,
    and return the roots of least height."""
    graph: list[list[int]] = [[] for _ in range(n)]
    for a, b in edges:
        graph[a].append(b)
        graph[b].append(a)
    heights = []
    for root in range(n):
        dist = [-1] * n
        dist[root] = 0
        queue = deque([root])
        while queue:
            node = queue.popleft()
            for nxt in graph[node]:
                if dist[nxt] == -1:
                    dist[nxt] = dist[node] + 1
                    queue.append(nxt)
        heights.append(max(dist))
    best = min(heights)
    return [root for root, h in enumerate(heights) if h == best]


def random_tree(rng: random.Random, n: int) -> list[list[int]]:
    """Join each node after the first to an earlier one, under a random
    labelling, with each edge's ends in random order."""
    label = list(range(n))
    rng.shuffle(label)
    edges = []
    for i in range(1, n):
        a, b = label[i], label[rng.randrange(i)]
        edges.append([a, b] if rng.random() < 0.5 else [b, a])
    rng.shuffle(edges)
    return edges


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("n, edges, want", [
    # same cases as Test_findMinHeightTrees in go/dsa/topological_sort/find_min_height_trees_test.go
    (1, [], [0]),
    (2, [[0, 1]], [0, 1]),
    (4, [[1, 0], [1, 2], [1, 3]], [1]),
    (6, [[3, 0], [3, 1], [3, 2], [3, 4], [5, 4]], [3, 4]),
    (5, [[0, 1], [1, 2], [2, 3], [3, 4]], [2]),
    (4, [[0, 1], [1, 2], [2, 3]], [1, 2]),
    # the long arm 0-1-2-3-4 decides the centre, not the busy node 5
    (9, [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [5, 7], [5, 8]], [3]),
], ids=["single_node", "two_nodes", "leetcode_example1_star", "leetcode_example2",
        "chain_of_five_one_center", "chain_of_four_two_centers", "long_arm_beats_high_degree"])
def test_findMinHeightTrees(method, n, edges, want):
    assert sorted(getattr(Solution(), method)(n, edges)) == want


def test_findMinHeightTrees_matches_brute():
    rng = random.Random(3)
    sol = Solution()
    for _ in range(2000):
        n = rng.randint(1, 30)
        edges = random_tree(rng, n)
        want = min_height_roots_brute(n, edges)
        for method in METHODS:
            assert sorted(getattr(sol, method)(n, edges)) == want, (method, n, edges)


@pytest.mark.parametrize("method", METHODS)
def test_findMinHeightTrees_large_inputs(method):
    rng = random.Random(4)
    n = 20000  # LeetCode's limit
    solve = getattr(Solution(), method)

    # a path of 20,000 nodes in random order: its two middle nodes
    path = list(range(n))
    rng.shuffle(path)
    path_edges = [[path[i - 1], path[i]] for i in range(1, n)]
    assert sorted(solve(n, path_edges)) == sorted([path[n // 2 - 1], path[n // 2]])

    # a star: the hub
    assert solve(n, [[i, 0] for i in range(1, n)]) == [0]

    # a random tree, against the brute force at 1000 nodes and against the
    # other version at 20,000
    small = random_tree(rng, 1000)
    assert sorted(solve(1000, small)) == min_height_roots_brute(1000, small)
    big = random_tree(rng, n)
    other = METHODS[1 - METHODS.index(method)]
    assert sorted(solve(n, big)) == sorted(getattr(Solution(), other)(n, big))
