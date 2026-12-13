"""
Dijkstra, and the LeetCode problems solved with it: cheapest flights within
k stops, network delay time, path with minimum effort, path with maximum
probability, the maze II and the maze III

translated from go/dsa/shortest_path/dijkstra.go
"""

import heapq
import math


def dijkstra(graph: list[list[tuple[int, int]]], src: int) -> list[float]:
    """
    Dijkstra: shortest distances from src when no edge weight is negative

    graph[u] lists u's edges as (v, weight); an unreachable node's
    distance is math.inf.

    Pop the closest node not yet settled; its distance is final, because any
    other route to it leaves the settled nodes through a node at least as
    far away. Lazy deletion: push a node again each time its distance
    improves, and skip a popped entry that costs more than dist[node].

    Other path costs work too, as long as extending a path never improves it:
       min-heap on the largest step along the path: 1631, 778
       max-heap on the smallest value along the path: 1102 (premium)
       max-heap on a product of probabilities: 1514

    Time: O(E log E), at most one push per edge
    Space: O(V + E) for dist and the heap
    translated from go/dsa/shortest_path/dijkstra.go (dijkstra)
    """
    dist = [math.inf] * len(graph)
    dist[src] = 0
    heap = [(0, src)]  # (cost, node)

    while heap:
        cost, node = heapq.heappop(heap)

        # stale: dist[node] improved after this entry was pushed
        if cost > dist[node]:
            continue

        for nei, weight in graph[node]:
            new_cost = cost + weight
            if new_cost < dist[nei]:  # push only an improvement
                dist[nei] = new_cost
                heapq.heappush(heap, (new_cost, nei))
    return dist


class Solution:
    """
    787. Cheapest Flights Within K Stops

    Find the cheapest price from src to dst with at most k stops, or -1.

    Dijkstra on (cost, city, stops): the heap pops the cheapest route first,
    so the first time dst pops, its cost is the answer. A city popped again
    with no fewer stops than before is skipped: the earlier route cost no
    more and has at least as many flights left. Without that skip, routes
    that tie are all expanded, and the work doubles with each layer of a
    graph like 0 → {1,2} → {3,4} → ... → dst.

    Time: O(K·E·log(K·E)): a city is expanded at most K+1 times, with
        fewer stops each time, and each expansion pushes one state per flight
    Space: O(N + K·E) for the graph, min_stops and the heap
    translated from go/dsa/shortest_path/dijkstra.go
    """

    def findCheapestPrice(self, n: int, flights: list[list[int]], src: int, dst: int, k: int) -> int:
        graph = [[] for _ in range(n)]
        for frm, to, price in flights:
            graph[frm].append((to, price))

        # stops counts the flights taken so far: k stops allow k+1 flights
        heap = [(0, src, 0)]  # (cost, node, stops)

        # min_stops[node] = fewest stops of any route expanded from node so far
        min_stops = [math.inf] * n

        while heap:
            cost, node, stops = heapq.heappop(heap)

            if node == dst:
                return cost

            # out of flights, or a route no dearer had no more stops
            if stops > k or stops >= min_stops[node]:
                continue
            min_stops[node] = stops

            for next_node, price in graph[node]:
                if stops + 1 < min_stops[next_node]:
                    heapq.heappush(heap, (cost + price, next_node, stops + 1))
        return -1

    """
    743. Network Delay Time

    Given a network of n nodes (1-indexed) and directed weighted edges in
    `times` ([src, dst, weight]), find the minimum time for a signal sent
    from node k to reach ALL nodes. Return -1 if any node is unreachable.

    Time: O(E log E): each edge triggers at most one push
    Space: O(V + E) for dist, the adjacency list and the heap
    translated from go/dsa/shortest_path/dijkstra.go
    """

    def networkDelayTime(self, times: list[list[int]], n: int, k: int) -> int:
        dist = [math.inf] * (n + 1)
        dist[k] = 0

        adj_list = [[] for _ in range(n + 1)]
        for src, dst, weight in times:
            adj_list[src].append((dst, weight))

        heap = [(0, k)]  # (cost, node)
        while heap:
            cost, node = heapq.heappop(heap)

            if cost > dist[node]:
                continue

            for nei, weight in adj_list[node]:
                new_cost = cost + weight
                if new_cost < dist[nei]:
                    dist[nei] = new_cost
                    heapq.heappush(heap, (new_cost, nei))

        delay = max(dist[1:])
        return -1 if delay == math.inf else delay

    """
    1631. Path With Minimum Effort

    A route's effort is the maximum absolute difference in heights between
    two consecutive cells of the route. Find the least effort from the
    top-left cell to the bottom-right one.

    Dijkstra where a path costs its largest step, not the sum of its steps:
    a step never lowers that cost, so a cell's first pop is final.
    dist[r][c] holds the least effort found so far to reach each cell.

    Time: O(mn log(mn)), at most four pushes per cell
    Space: O(mn)
    translated from go/dsa/shortest_path/dijkstra.go
    """

    def minimumEffortPath(self, heights: list[list[int]]) -> int:
        m, n = len(heights), len(heights[0])
        dist = [[math.inf] * n for _ in range(m)]
        dist[0][0] = 0
        heap = [(0, 0, 0)]  # (effort, row, col)

        while heap:
            cost, row, col = heapq.heappop(heap)

            if cost > dist[row][col]:
                continue

            for dr, dc in ((0, 1), (1, 0), (-1, 0), (0, -1)):
                r, c = row + dr, col + dc
                if not (0 <= r < m and 0 <= c < n):
                    continue

                new_cost = max(cost, abs(heights[r][c] - heights[row][col]))
                if new_cost < dist[r][c]:
                    dist[r][c] = new_cost
                    heapq.heappush(heap, (new_cost, r, c))

        return dist[m - 1][n - 1]

    """
    1514. Path with Maximum Probability

    Find the path from start_node to end_node in an undirected graph whose
    edges each succeed with a given probability, maximizing the product of
    those probabilities; return 0 if there is no path.

    Dijkstra with a max-heap: multiplying by a probability never raises it,
    so a node's first pop is final, just as a distance is with non-negative
    weights. Record a node's probability when it is pushed and push only a
    strict improvement, so routes that tie are never expanded twice.
    heapq is a min-heap, so it holds negated probabilities.

    Time: O(E log E), at most one push per edge direction
    Space: O(V + E)
    translated from go/dsa/shortest_path/dijkstra.go
    """

    def maxProbability(self, n: int, edges: list[list[int]], succProb: list[float],
                       start_node: int, end_node: int) -> float:
        graph = [[] for _ in range(n)]
        for (v1, v2), p in zip(edges, succProb):
            graph[v1].append((v2, p))
            graph[v2].append((v1, p))

        prob = [0.0] * n
        prob[start_node] = 1.0
        heap = [(-1.0, start_node)]  # (-probability, node)

        while heap:
            neg_prob, node = heapq.heappop(heap)
            cur = -neg_prob

            # stale: prob[node] improved after this entry was pushed
            if cur < prob[node]:
                continue

            for nei, p in graph[node]:
                new_prob = cur * p
                if new_prob > prob[nei]:
                    prob[nei] = new_prob
                    heapq.heappush(heap, (-new_prob, nei))

        return prob[end_node]

    """
    505. The Maze II

    A ball rolls in a maze until it hits a wall. Find the minimum distance
    from start to destination, or -1 if unreachable.

    Dijkstra over the cells where the ball can stop: each roll is an edge
    whose weight is the number of cells it crosses.

    Time: O(mn·(m+n+log(mn))): each cell is expanded once, its four rolls
        cross up to m+n cells, and it pushes up to four entries
    Space: O(mn)
    translated from go/dsa/shortest_path/dijkstra.go
    """

    def shortestDistance(self, maze: list[list[int]], start: list[int], destination: list[int]) -> int:
        rows, cols = len(maze), len(maze[0])
        dist = [[math.inf] * cols for _ in range(rows)]
        dist[start[0]][start[1]] = 0
        heap = [(0, start[0], start[1])]  # (distance, row, col)

        while heap:
            d, r, c = heapq.heappop(heap)
            if d > dist[r][c]:
                continue
            for dr, dc in ((0, 1), (0, -1), (1, 0), (-1, 0)):
                nr, nc, steps = r, c, 0
                while 0 <= nr + dr < rows and 0 <= nc + dc < cols and maze[nr + dr][nc + dc] == 0:
                    nr += dr
                    nc += dc
                    steps += 1
                if d + steps < dist[nr][nc]:
                    dist[nr][nc] = d + steps
                    heapq.heappush(heap, (d + steps, nr, nc))

        best = dist[destination[0]][destination[1]]
        return -1 if best == math.inf else best

    """
    499. The Maze III

    Same rolling mechanic as Maze II, but the ball falls into a hole when it
    passes through or lands on it. Return the lexicographically smallest path
    string ('d','l','r','u') with minimum total distance, or "impossible".

    Dijkstra on (distance, path) pairs, comparing distance first, then the
    path string. Two routes reaching a cell at the same distance can't have
    one path a prefix of the other, since every roll crosses at least one
    cell. So appending the same rolls to both keeps their order, and
    keeping only the best pair per cell is safe.

    Time: O(mn·(m+n) + mn·log(mn)·L), L the length of the longest path
        string compared
    Space: O(mn·L) for the stored paths
    translated from go/dsa/shortest_path/dijkstra.go
    """

    def findShortestWay(self, maze: list[list[int]], ball: list[int], hole: list[int]) -> str:
        rows, cols = len(maze), len(maze[0])
        hole_cell = (hole[0], hole[1])

        best = {(ball[0], ball[1]): (0, "")}  # cell -> best (distance, path)
        heap = [(0, "", ball[0], ball[1])]  # (distance, path, row, col)

        while heap:
            d, path, r, c = heapq.heappop(heap)
            if (d, path) > best[(r, c)]:
                continue
            if (r, c) == hole_cell:
                return path
            for dr, dc, ch in ((-1, 0, "u"), (0, -1, "l"), (0, 1, "r"), (1, 0, "d")):
                nr, nc, steps = r, c, 0
                while 0 <= nr + dr < rows and 0 <= nc + dc < cols and maze[nr + dr][nc + dc] == 0:
                    nr += dr
                    nc += dc
                    steps += 1
                    if (nr, nc) == hole_cell:
                        break
                if steps == 0:
                    continue
                label = (d + steps, path + ch)
                if label < best.get((nr, nc), (math.inf, "")):
                    best[(nr, nc)] = label
                    heapq.heappush(heap, (d + steps, path + ch, nr, nc))
        return "impossible"
