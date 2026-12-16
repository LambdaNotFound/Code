"""Topological order of a directed graph, or a report of a cycle.

Kahn's algorithm peels nodes with no incoming edges; the DFS version emits
nodes in reverse post-order. Edges are (u, v) meaning u comes before v;
LeetCode's course pairs [a, b] mean b before a, so flip them. The DFS is
iterative because n reaches 2000 in 210, past Python's recursion limit.
Lines marked SLOT change from problem to problem.
"""

from collections import deque


def topo_sort(n: int, edges: list[list[int]]) -> list[int] | None:
    """Kahn's algorithm; None on a cycle (fewer than n nodes come out). 207, 210, 1136.

    >>> topo_sort(4, [[0, 1], [0, 2], [1, 3], [2, 3]])
    [0, 1, 2, 3]
    >>> topo_sort(2, [[0, 1], [1, 0]]) is None
    True
    """
    adj: list[list[int]] = [[] for _ in range(n)]
    indeg = [0] * n
    for u, v in edges:
        adj[u].append(v)
        indeg[v] += 1
    queue = deque(v for v in range(n) if indeg[v] == 0)
    order = []
    while queue:
        u = queue.popleft()
        order.append(u)
        for v in adj[u]:  # SLOT: per-node work, e.g. a DP over the order
            indeg[v] -= 1
            if indeg[v] == 0:
                queue.append(v)
    return order if len(order) == n else None


WHITE, GRAY, BLACK = 0, 1, 2


def topo_sort_dfs(n: int, edges: list[list[int]]) -> list[int] | None:
    """Three-colour DFS, iterative; reaching a GRAY node is a cycle. 207, 210, 802.

    >>> topo_sort_dfs(4, [[0, 1], [0, 2], [1, 3], [2, 3]])
    [0, 2, 1, 3]
    >>> topo_sort_dfs(3, [[0, 1], [1, 2], [2, 1]]) is None
    True
    >>> len(topo_sort_dfs(5000, [[i, i + 1] for i in range(4999)]))  # a 5000-node chain
    5000
    """
    adj: list[list[int]] = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
    color = [WHITE] * n
    order = []
    for root in range(n):
        if color[root] != WHITE:
            continue
        color[root] = GRAY
        stack = [(root, iter(adj[root]))]  # each frame remembers where its loop stopped
        while stack:
            u, it = stack[-1]
            for v in it:
                if color[v] == GRAY:
                    return None  # back edge
                if color[v] == WHITE:
                    color[v] = GRAY
                    stack.append((v, iter(adj[v])))
                    break
            else:  # every successor finished
                color[u] = BLACK
                order.append(u)
                stack.pop()
    return order[::-1]


def find_min_height_trees(n: int, edges: list[list[int]]) -> list[int]:
    """Tree centre by trimming leaves layer by layer. 310.

    >>> find_min_height_trees(4, [[1, 0], [1, 2], [1, 3]])
    [1]
    >>> find_min_height_trees(6, [[3, 0], [3, 1], [3, 2], [3, 4], [5, 4]]), find_min_height_trees(1, [])
    ([3, 4], [0])
    """
    if n == 1:
        return [0]
    adj: list[list[int]] = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    degree = [len(a) for a in adj]
    leaves = [v for v in range(n) if degree[v] == 1]
    remaining = n
    while remaining > 2:
        remaining -= len(leaves)
        nxt = []
        for leaf in leaves:
            for v in adj[leaf]:
                degree[v] -= 1
                if degree[v] == 1:
                    nxt.append(v)
        leaves = nxt
    return leaves


def alien_order(words: list[str]) -> str:
    """Alphabet order from a sorted word list, or "" if none exists. 269, 953.

    >>> alien_order(["wrt", "wrf", "er", "ett", "rftt"]), alien_order(["z", "x"])
    ('wertf', 'zx')
    >>> alien_order(["z", "x", "z"]), alien_order(["abc", "ab"])
    ('', '')
    """
    adj: dict[str, set[str]] = {c: set() for w in words for c in w}
    for a, b in zip(words, words[1:]):  # SLOT: how the edges are derived
        for x, y in zip(a, b):
            if x != y:
                adj[x].add(y)  # a set, so a repeated pair counts once
                break
        else:
            if len(a) > len(b):
                return ""  # "abc" before "ab"
    indeg = dict.fromkeys(adj, 0)
    for targets in adj.values():
        for y in targets:
            indeg[y] += 1
    queue = deque(c for c in adj if indeg[c] == 0)
    order = []
    while queue:
        c = queue.popleft()
        order.append(c)
        for y in adj[c]:
            indeg[y] -= 1
            if indeg[y] == 0:
                queue.append(y)
    return "".join(order) if len(order) == len(adj) else ""
