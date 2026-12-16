"""Graph modeling: adjacency lists from an edge list, two-coloring
(bipartite check), and deep-copying a graph of objects.

Traversal orders live in ../bfs, ../dfs, ../topological_sort and
../shortest_path. Lines marked SLOT change from problem to problem.
"""

from collections import deque


class Node:
    """LeetCode's graph node for 133."""

    def __init__(self, val: int = 0, neighbors: "list[Node] | None" = None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []


def build_adjacency(n: int, edges: list[list[int]], directed: bool = False) -> list[list[int]]:
    """Adjacency lists over nodes 0..n-1. 261, 323, 547, 1971.

    >>> build_adjacency(3, [[0, 1], [1, 2]]), build_adjacency(3, [[0, 1], [1, 2]], directed=True)
    ([[1], [0, 2], [1]], [[1], [2], []])
    """
    adj: list[list[int]] = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        if not directed:
            adj[v].append(u)
    return adj


def is_bipartite(adj: list[list[int]]) -> bool:
    """Two-color by BFS; a same-colored neighbor is an odd cycle. 785, 886.

    >>> is_bipartite([[1, 3], [0, 2], [1, 3], [0, 2]]), is_bipartite([[1, 2], [0, 2], [0, 1]])
    (True, False)
    """
    color: dict[int, int] = {}
    for start in range(len(adj)):
        if start in color:
            continue
        color[start] = 0
        queue = deque([start])
        while queue:
            u = queue.popleft()
            for v in adj[u]:
                if v not in color:
                    color[v] = 1 - color[u]
                    queue.append(v)
                elif color[v] == color[u]:  # SLOT: the conflict rule
                    return False
    return True


def clone_graph(node: Node | None) -> Node | None:
    """Deep-copy the graph reachable from node. 133, 138.

    The dict from original to clone is the visited set; BFS avoids the
    recursion limit.

    >>> n = [Node(i) for i in range(1, 5)]
    >>> for i in range(4):
    ...     n[i].neighbors = [n[(i + 1) % 4], n[(i + 3) % 4]]
    >>> c = clone_graph(n[0])
    >>> c is not n[0], c.val, [x.val for x in c.neighbors], c.neighbors[0].neighbors[1] is c
    (True, 1, [2, 4], True)
    """
    if node is None:
        return None
    clones = {node: Node(node.val)}
    queue = deque([node])
    while queue:
        cur = queue.popleft()
        for nb in cur.neighbors:
            if nb not in clones:
                clones[nb] = Node(nb.val)  # register before enqueueing
                queue.append(nb)
            clones[cur].neighbors.append(clones[nb])
    return clones[node]
