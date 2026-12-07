"""
Unit tests for graph.py — BFS, DFS and LeetCode 133
"""

import pytest

from dsa.graph.graph import Node, Solution, bfs, dfs


def build_graph(adj: list[list[int]]) -> Node | None:
    """LeetCode's adjacency list, adj[i] the neighbors of node i+1; returns node 1."""
    if not adj:
        return None
    nodes = [Node(i + 1) for i in range(len(adj))]
    for node, neighbors in zip(nodes, adj):
        node.neighbors = [nodes[val - 1] for val in neighbors]
    return nodes[0]


def values(nodes: list[Node]) -> list[int]:
    return [node.val for node in nodes]


def adjacency(root: Node) -> list[list[int]]:
    """The graph back as LeetCode's adjacency list, nodes numbered by value."""
    nodes = sorted(bfs(root), key=lambda node: node.val)
    return [[neighbor.val for neighbor in node.neighbors] for node in nodes]


def test_bfs_and_dfs_orders():
    # same graph as Test_BFS_DFS in go/dsa/graph/graph_test.go: 1 → 2 → 4 → 1
    # and 1 → 3 → 4, with 5 unreachable
    nodes = {i: Node(i) for i in range(1, 6)}
    nodes[1].neighbors = [nodes[2], nodes[3]]
    nodes[2].neighbors = [nodes[4]]
    nodes[3].neighbors = [nodes[4]]
    nodes[4].neighbors = [nodes[1]]  # a cycle back to the start
    nodes[5].neighbors = [nodes[1]]  # points in, but nothing points to it
    assert values(bfs(nodes[1])) == [1, 2, 3, 4]
    assert values(dfs(nodes[1])) == [1, 2, 4, 3]

    lone = Node(7)
    assert values(bfs(lone)) == [7] and values(dfs(lone)) == [7]
    assert bfs(None) == [] and dfs(None) == []

    square = build_graph([[2, 4], [1, 3], [2, 4], [1, 3]])
    assert values(bfs(square)) == [1, 2, 4, 3]
    assert values(dfs(square)) == [1, 2, 3, 4]


def test_dfs_long_path():
    # 5,000 nodes in a row: recursion would pass Python's limit of 1,000
    nodes = [Node(i) for i in range(5000)]
    for a, b in zip(nodes, nodes[1:]):
        a.neighbors.append(b)
    assert values(dfs(nodes[0])) == list(range(5000))


COMPLETE_100 = [[j for j in range(1, 101) if j != i] for i in range(1, 101)]


@pytest.mark.parametrize("method", ["cloneGraphDFS", "cloneGraphBFS"])
@pytest.mark.parametrize("adj", [
    # same cases as Test_cloneGraph in go/dsa/graph/graph_test.go
    [[2, 4], [1, 3], [2, 4], [1, 3]],  # LeetCode example 1, the square
    [[]],                              # LeetCode example 2, a lone node
    [],                                # LeetCode example 3, an empty graph
    [[2], [1]],
    [[2, 3], [1, 3], [1, 2]],
    [[2], [1, 3], [2, 4], [3]],
    COMPLETE_100,                      # LeetCode's most nodes, each linked to every other
])
def test_clone_graph(method, adj):
    root = build_graph(adj)
    copied = getattr(Solution(), method)(root)
    if root is None:
        assert copied is None
        return
    assert adjacency(copied) == adj  # same values and links, in order
    originals = {id(node) for node in bfs(root)}
    copies = bfs(copied)
    assert len(copies) == len(originals)  # one copy per original
    assert not any(id(node) in originals for node in copies)  # a deep copy
