"""Weighted shortest paths: Dijkstra with lazy deletion, its minimax form on
a grid, Bellman-Ford limited to k edges, and 0-1 BFS.

heapq is a min-heap of (distance, node) tuples; a better distance pushes a
new tuple and the stale one is skipped when popped. Unreachable nodes keep
math.inf. Lines marked SLOT change from problem to problem.
"""

import heapq
from collections import deque
from math import inf


def dijkstra(adj: list[list[tuple[int, int]]], src: int) -> list[float]:
    """Shortest distance from src; adj[u] = [(v, w), ...], w >= 0. 743, 1514, 1976, 505.

    >>> adj = [[(1, 4), (2, 1)], [(3, 1)], [(1, 2), (3, 5)], [], []]
    >>> dijkstra(adj, 0)
    [0, 3, 1, 4, inf]
    """
    dist: list[float] = [inf] * len(adj)
    dist[src] = 0
    heap = [(0, src)]
    while heap:
        d, u = heapq.heappop(heap)
        if d > dist[u]:
            continue  # stale entry
        for v, w in adj[u]:
            if (nd := d + w) < dist[v]:  # SLOT: how path costs combine
                dist[v] = nd
                heapq.heappush(heap, (nd, v))
    return dist


def minimum_effort_path(heights: list[list[int]]) -> int:
    """Least maximum height step from top-left to bottom-right. 1631, 778, 1102.

    >>> minimum_effort_path([[1, 2, 2], [3, 8, 2], [5, 3, 5]])
    2
    >>> minimum_effort_path([[1, 2, 3], [3, 8, 4], [5, 3, 5]]), minimum_effort_path([[7]])
    (1, 0)
    """
    rows, cols = len(heights), len(heights[0])
    effort = [[inf] * cols for _ in range(rows)]
    effort[0][0] = 0
    heap = [(0, 0, 0)]
    while heap:
        e, r, c = heapq.heappop(heap)
        if (r, c) == (rows - 1, cols - 1):
            return e  # the first pop of a cell is final
        if e > effort[r][c]:
            continue
        for nr, nc in ((r, c + 1), (r + 1, c), (r, c - 1), (r - 1, c)):
            if 0 <= nr < rows and 0 <= nc < cols:
                ne = max(e, abs(heights[nr][nc] - heights[r][c]))  # SLOT: max, not sum
                if ne < effort[nr][nc]:
                    effort[nr][nc] = ne
                    heapq.heappush(heap, (ne, nr, nc))
    raise AssertionError("the target cell is always reachable")


def find_cheapest_price(n: int, flights: list[list[int]], src: int, dst: int, k: int) -> int:
    """Cheapest src -> dst with at most k stops: k+1 Bellman-Ford rounds. 787.

    >>> flights = [[0, 1, 100], [1, 2, 100], [2, 0, 100], [1, 3, 600], [2, 3, 200]]
    >>> find_cheapest_price(4, flights, 0, 3, 1)
    700
    >>> tri = [[0, 1, 100], [1, 2, 100], [0, 2, 500]]
    >>> find_cheapest_price(3, tri, 0, 2, 1), find_cheapest_price(3, tri, 0, 2, 0)
    (200, 500)
    >>> find_cheapest_price(3, [[0, 1, 5]], 0, 2, 1)
    -1
    """
    dist: list[float] = [inf] * n
    dist[src] = 0
    for _ in range(k + 1):  # SLOT: number of rounds = max edges
        prev = dist[:]  # relax from the last round only, so a round can't chain edges
        for u, v, w in flights:
            if prev[u] + w < dist[v]:
                dist[v] = prev[u] + w
    return -1 if dist[dst] == inf else int(dist[dst])


def zero_one_bfs(adj: list[list[tuple[int, int]]], src: int) -> list[float]:
    """Shortest distances with weights in {0, 1}; deque instead of heap. 1368, 2290.

    >>> zero_one_bfs([[(1, 1), (2, 0)], [(3, 1)], [(1, 0), (3, 1)], []], 0)
    [0, 0, 0, 1]
    """
    dist: list[float] = [inf] * len(adj)
    dist[src] = 0
    dq = deque([src])
    while dq:
        u = dq.popleft()
        for v, w in adj[u]:
            if (nd := dist[u] + w) < dist[v]:
                dist[v] = nd
                if w == 0:
                    dq.appendleft(v)
                else:
                    dq.append(v)
    return dist
