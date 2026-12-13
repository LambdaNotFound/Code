"""
Unit tests for dijkstra.py — Dijkstra and LeetCode 787, 743, 1631, 1514,
505, 499; 787's Bellman-Ford version in bellman_ford.py is tested here too
"""

import math
import random
from collections import deque

import pytest

from dsa.shortest_path.bellman_ford import Solution as BellmanFordSolution
from dsa.shortest_path.dijkstra import Solution, dijkstra

INF = math.inf
DIRS4 = ((0, 1), (1, 0), (0, -1), (-1, 0))


@pytest.mark.parametrize("graph, src, want", [
    # single node, no edges
    ([[]], 0, [0]),
    # 0→1 cost 5
    ([[(1, 5)], []], 0, [0, 5]),
    # diamond: 0→1→3 = 3 beats 0→2→3 = 5
    ([[(1, 1), (2, 4)], [(3, 2)], [(3, 1)], []], 0, [0, 1, 4, 3]),
    # two 0→1 edges, costs 1 and 10: the dearer entry goes stale
    ([[(1, 1), (1, 10)], []], 0, [0, 1]),
    # node 2 unreachable
    ([[(1, 3)], [], []], 0, [0, 3, INF]),
    # src 2
    ([[(1, 7)], [(3, 2)], [(0, 10), (1, 4)], []], 2, [10, 4, 0, 6]),
    # 0→1→2→0 cycle must not loop
    ([[(1, 1)], [(2, 2)], [(0, 1)]], 0, [0, 1, 3]),
    # two routes to 2 both cost 3
    ([[(1, 1), (2, 3)], [(2, 2)], []], 0, [0, 1, 3]),
    # chain, each weight 5
    ([[(1, 5)], [(2, 5)], [(3, 5)], [(4, 5)], []], 0, [0, 5, 10, 15, 20]),
    # 1 is cheaper via 2 (3 + 4 = 7) than directly (10)
    ([[(1, 10), (2, 3)], [(3, 2)], [(1, 4), (3, 8)], []], 0, [0, 7, 3, 9]),
])
def test_dijkstra(graph, src, want):
    assert dijkstra(graph, src) == want


CHEAPEST_PRICE_METHODS = [Solution().findCheapestPrice, BellmanFordSolution().findCheapestPriceBellmanFord]


@pytest.mark.parametrize("method", CHEAPEST_PRICE_METHODS)
@pytest.mark.parametrize("n, flights, src, dst, k, want", [
    # LeetCode examples
    (4, [[0, 1, 100], [1, 2, 100], [2, 0, 100], [1, 3, 600], [2, 3, 200]], 0, 3, 1, 700),
    (3, [[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 1, 200),
    (3, [[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 0, 500),
    # no path
    (3, [[0, 1, 100]], 0, 2, 1, -1),
    # direct flight
    (2, [[0, 1, 50]], 0, 1, 0, 50),
    # 0→1→2→3 needs 2 stops; k=1 leaves only 0→3
    (4, [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 100]], 0, 3, 1, 100),
    # 1 is reached via 2 for 2 and via 3 for 6, both with one stop; the dearer is skipped
    (5, [[0, 2, 1], [0, 3, 1], [2, 1, 1], [3, 1, 5], [1, 4, 1]], 0, 4, 2, 3),
    # k larger than needed
    (3, [[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 2, 200),
    # 0→1→2→1 cycle
    (3, [[0, 1, 10], [1, 2, 20], [2, 1, 5]], 0, 2, 2, 30),
    # cheap route needs 2 stops: k=1 can't, k=2 can
    (4, [[0, 1, 1], [1, 2, 4], [2, 3, 5], [0, 3, 100]], 0, 3, 1, 100),
    (4, [[0, 1, 1], [1, 2, 4], [2, 3, 5], [0, 3, 100]], 0, 3, 2, 10),
    # k=0 and no direct flight
    (3, [[0, 1, 50], [1, 2, 50]], 0, 2, 0, -1),
    # two one-stop routes, 15 and 8
    (4, [[0, 1, 10], [1, 3, 5], [0, 2, 3], [2, 3, 5]], 0, 3, 1, 8),
])
def test_find_cheapest_price(method, n, flights, src, dst, k, want):
    assert method(n, flights, src, dst, k) == want


@pytest.mark.parametrize("times, n, k, want", [
    # LeetCode examples
    ([[2, 1, 1], [2, 3, 1], [3, 4, 1]], 4, 2, 2),
    ([[1, 2, 1]], 2, 1, 1),
    # single node, already reached
    ([], 1, 1, 0),
    # node 3 unreachable
    ([[1, 2, 1]], 3, 1, -1),
    # source has no outgoing edges
    ([[2, 3, 5]], 3, 1, -1),
    # star: the slowest spoke decides
    ([[1, 2, 5], [1, 3, 3], [1, 4, 8]], 4, 1, 8),
    # 1→2→3 (2) beats 1→3 (10)
    ([[1, 2, 1], [2, 3, 1], [1, 3, 10]], 3, 1, 2),
    # chain
    ([[1, 2, 1], [2, 3, 1], [3, 4, 1], [4, 5, 1]], 5, 1, 4),
    # source 3 reaches neither 1 nor 2
    ([[1, 2, 1], [2, 3, 1]], 3, 3, -1),
    # 1→2→3→1 cycle
    ([[1, 2, 1], [2, 3, 1], [3, 1, 1]], 3, 1, 2),
])
def test_network_delay_time(times, n, k, want):
    assert Solution().networkDelayTime(times, n, k) == want


@pytest.mark.parametrize("heights, want", [
    ([[5]], 0),
    ([[1, 5]], 4),
    ([[1], [5]], 4),
    ([[3, 3, 3], [3, 3, 3], [3, 3, 3]], 0),
    # LeetCode examples
    ([[1, 2, 2], [3, 8, 2], [5, 3, 5]], 2),
    ([[1, 2, 3], [3, 8, 4], [5, 3, 5]], 1),
    ([[1, 2, 1, 1, 1], [1, 2, 1, 2, 1], [1, 2, 1, 2, 1], [1, 2, 1, 2, 1], [1, 1, 1, 2, 1]], 0),
    # down then right (1) beats right then down (9)
    ([[1, 10], [2, 3]], 1),
    # effort is the largest step, not the sum
    ([[1, 2, 10], [1, 1, 1]], 0),
    ([[1, 3, 1, 4]], 3),
    ([[1, 1, 1], [5, 5, 1], [5, 5, 1]], 0),
    # every route crosses a cliff
    ([[1, 100], [100, 1]], 99),
])
def test_minimum_effort_path(heights, want):
    assert Solution().minimumEffortPath(heights) == want


@pytest.mark.parametrize("n, edges, succ_prob, start, end, want", [
    # LeetCode examples
    (3, [[0, 1], [1, 2], [0, 2]], [0.5, 0.5, 0.2], 0, 2, 0.25),
    (3, [[0, 1], [1, 2], [0, 2]], [0.5, 0.5, 0.3], 0, 2, 0.3),
    (3, [[0, 1]], [0.5], 0, 2, 0.0),
    # one edge
    (2, [[0, 1]], [0.8], 0, 1, 0.8),
    # an edge that always fails is no path at all
    (2, [[0, 1]], [0.0], 0, 1, 0.0),
    # 0.9 × 0.9 beats 0.5
    (3, [[0, 1], [1, 2], [0, 2]], [0.9, 0.9, 0.5], 0, 2, 0.81),
    # separate components
    (4, [[0, 1], [2, 3]], [0.5, 0.5], 0, 3, 0.0),
])
def test_max_probability(n, edges, succ_prob, start, end, want):
    assert Solution().maxProbability(n, edges, succ_prob, start, end) == pytest.approx(want)


MAZE_1 = [
    [0, 0, 1, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 1, 0],
    [1, 1, 0, 1, 1],
    [0, 0, 0, 0, 0],
]
MAZE_2 = [
    [0, 0, 0, 0, 0],
    [1, 1, 0, 0, 1],
    [0, 0, 0, 0, 0],
    [0, 1, 0, 0, 1],
    [0, 1, 0, 0, 0],
]
RING = [[0, 0, 0], [0, 1, 0], [0, 0, 0]]


@pytest.mark.parametrize("maze, start, destination, want", [
    # LeetCode examples
    (MAZE_1, [0, 4], [4, 4], 12),
    (MAZE_1, [0, 4], [3, 2], -1),
    (MAZE_2, [4, 3], [0, 1], -1),
    # one roll to the end of a corridor
    ([[0, 0, 0, 0, 0]], [0, 0], [0, 4], 4),
    # (1, 2) is open but the ball always rolls through it
    (RING, [0, 0], [1, 2], -1),
    # two routes of 4
    (RING, [0, 0], [2, 2], 4),
    # walls force the perimeter: 4 + 2 either way
    ([[0, 0, 0, 0, 0], [0, 1, 1, 1, 0], [0, 0, 0, 0, 0]], [0, 0], [2, 4], 6),
])
def test_shortest_distance(maze, start, destination, want):
    assert Solution().shortestDistance(maze, start, destination) == want


@pytest.mark.parametrize("maze, ball, hole, want", [
    # LeetCode examples
    (MAZE_2, [4, 3], [0, 1], "lul"),
    (MAZE_2, [4, 3], [3, 0], "impossible"),
    # the ball drops into the hole mid-roll
    ([[0, 0, 0, 0, 0]], [0, 0], [0, 2], "r"),
    # "ru" and "ur" both cover 4 cells; "ru" is smaller
    (RING, [2, 0], [0, 2], "ru"),
    # the wall at (1, 0) blocks rolling down first
    ([[0, 0, 0], [1, 0, 0], [0, 0, 0]], [0, 0], [2, 2], "rd"),
])
def test_find_shortest_way(maze, ball, hole, want):
    assert Solution().findShortestWay(maze, ball, hole) == want


# ---------------------------------------------------------------------------
# Brute-force checks and LeetCode-size inputs
# ---------------------------------------------------------------------------

def random_edges(rng, n, count, lo, hi, undirected=False):
    """count edges [u, v, w] with u != v, at most one per ordered pair (per
    unordered pair when undirected), and w in [lo, hi]."""
    seen, edges = set(), []
    while len(edges) < count:
        u, v = rng.randrange(n), rng.randrange(n)
        if u == v or (u, v) in seen:
            continue
        seen.add((u, v))
        if undirected:
            seen.add((v, u))
        edges.append([u, v, rng.randint(lo, hi)])
    return edges


def adjacency(n, edges):
    graph = [[] for _ in range(n)]
    for u, v, w in edges:
        graph[u].append((v, w))
    return graph


def floyd_warshall(n, edges):
    """All-pairs shortest distances over directed edges, INF for no path.
    Negative edges are fine; d[v][v] < 0 puts v on a negative cycle."""
    d = [[0 if i == j else INF for j in range(n)] for i in range(n)]
    for u, v, w in edges:
        d[u][v] = min(d[u][v], w)
    for m in range(n):
        row_m = d[m]
        for i in range(n):
            d_im = d[i][m]
            if d_im < INF:
                d[i] = [min(a, d_im + b) for a, b in zip(d[i], row_m)]
    return d


def delay_from(row):
    """743's answer from one Floyd-Warshall row."""
    return -1 if INF in row else max(row)


def one_indexed(edges):
    return [[u + 1, v + 1, w] for u, v, w in edges]


def cheapest_price_brute(flights, src, dst, k):
    """Try every route of at most k+1 flights."""
    best = INF

    def fly(city, cost, flown):
        nonlocal best
        if city == dst:
            best = min(best, cost)
            return
        if flown == k + 1:
            return
        for frm, to, price in flights:
            if frm == city:
                fly(to, cost + price, flown + 1)

    fly(src, 0, 0)
    return -1 if best == INF else best


def minimum_effort_by_threshold(heights):
    """Binary-search the steps in the grid for the smallest limit under which
    a BFS reaches the bottom-right cell."""
    m, n = len(heights), len(heights[0])
    steps = sorted({0} | {
        abs(heights[r][c] - heights[r2][c2])
        for r in range(m) for c in range(n)
        for r2, c2 in ((r + 1, c), (r, c + 1)) if r2 < m and c2 < n
    })

    def reaches(limit):
        seen, queue = {(0, 0)}, deque([(0, 0)])
        while queue:
            r, c = queue.popleft()
            for dr, dc in DIRS4:
                nr, nc = r + dr, c + dc
                if (0 <= nr < m and 0 <= nc < n and (nr, nc) not in seen
                        and abs(heights[nr][nc] - heights[r][c]) <= limit):
                    seen.add((nr, nc))
                    queue.append((nr, nc))
        return (m - 1, n - 1) in seen

    lo, hi = 0, len(steps) - 1
    while lo < hi:
        mid = (lo + hi) // 2
        if reaches(steps[mid]):
            hi = mid
        else:
            lo = mid + 1
    return steps[lo]


def max_probability_brute(n, edges, succ_prob, start, end):
    """Try every simple path: a cycle can only lower a product."""
    best, on_path = 0.0, [False] * n

    def walk(node, prob):
        nonlocal best
        if node == end:
            best = max(best, prob)
            return
        on_path[node] = True
        for (u, v), p in zip(edges, succ_prob):
            for a, b in ((u, v), (v, u)):
                if a == node and not on_path[b]:
                    walk(b, prob * p)
        on_path[node] = False

    walk(start, 1.0)
    return best


def layered_graph(layers):
    """Node 0 links to a pair of nodes, each pair to both nodes of the next,
    and the last pair to node n-1: 2**layers routes that tie, over
    4*layers edges."""
    n = 2 * layers + 2
    edges = [[0, 1], [0, 2]]
    for layer in range(1, layers):
        a, b = 2 * layer - 1, 2 * layer
        edges += [[a, a + 2], [a, b + 2], [b, a + 2], [b, b + 2]]
    edges += [[n - 3, n - 1], [n - 2, n - 1]]
    return n, edges


MOVES = ((1, 0, "d"), (0, -1, "l"), (0, 1, "r"), (-1, 0, "u"))


def open_cell(maze, r, c):
    return 0 <= r < len(maze) and 0 <= c < len(maze[0]) and maze[r][c] == 0


def maze_brute(maze, start, target, hole):
    """Try every route that never stops twice on one cell (a repeat only adds
    distance); return the least distance to target and the smallest path at
    that distance. With hole set, the ball stops on target mid-roll (499);
    without it, only a wall stops it (505)."""
    best = (-1, "impossible")
    stopped = set()

    def roll(r, c, dist, path):
        nonlocal best
        if [r, c] == list(target):
            if best[0] == -1 or (dist, path) < best:
                best = (dist, path)
            return
        stopped.add((r, c))
        for dr, dc, ch in MOVES:
            nr, nc, steps = r, c, 0
            while open_cell(maze, nr + dr, nc + dc):
                nr, nc, steps = nr + dr, nc + dc, steps + 1
                if hole and [nr, nc] == list(target):
                    break
            if steps and (nr, nc) not in stopped:
                roll(nr, nc, dist + steps, path + ch)
        stopped.discard((r, c))

    roll(start[0], start[1], 0, "")
    return best


def maze_bfs(maze, start, target, hole):
    """Move the ball one cell per step, so every step costs 1 and a BFS by
    layers finds the least distance. A state is a cell and the direction the
    ball rolls in, or STILL; each layer keeps the smallest path per state.
    Same results as maze_brute, fast enough for 100 x 100."""
    still = -1
    target = (target[0], target[1])

    def arrive(r, c, d):
        dr, dc, _ = MOVES[d]
        if (hole and (r, c) == target) or not open_cell(maze, r + dr, c + dc):
            return (r, c, still)
        return (r, c, d)

    goal = (*target, still)
    first = (start[0], start[1], still)
    seen, layer, dist = {first}, {first: ""}, 0
    while layer:
        if goal in layer:
            return dist, layer[goal]
        nxt = {}
        for (r, c, d), path in layer.items():
            if d == still:
                moves = [(i, path + ch) for i, (dr, dc, ch) in enumerate(MOVES) if open_cell(maze, r + dr, c + dc)]
            else:
                moves = [(d, path)]
            for i, new_path in moves:
                s = arrive(r + MOVES[i][0], c + MOVES[i][1], i)
                if s in nxt:
                    nxt[s] = min(nxt[s], new_path)
                elif s not in seen:
                    seen.add(s)
                    nxt[s] = new_path
        layer, dist = nxt, dist + 1
    return -1, "impossible"


def reachable_stops(maze, start):
    """The cells other than start where the ball can come to rest."""
    seen, queue, stops = {tuple(start)}, deque([tuple(start)]), []
    while queue:
        r, c = queue.popleft()
        for dr, dc, _ in MOVES:
            nr, nc = r, c
            while open_cell(maze, nr + dr, nc + dc):
                nr, nc = nr + dr, nc + dc
            if (nr, nc) not in seen:
                seen.add((nr, nc))
                queue.append((nr, nc))
                stops.append([nr, nc])
    return stops


def random_maze(rng, rows, cols, wall_rate):
    """A rows x cols maze with walls at wall_rate, and its open cells."""
    maze = [[1 if rng.random() < wall_rate else 0 for _ in range(cols)] for _ in range(rows)]
    return maze, [[r, c] for r in range(rows) for c in range(cols) if maze[r][c] == 0]


def test_dijkstra_matches_floyd_warshall():
    rng = random.Random(743)
    for _ in range(300):
        n = rng.randint(1, 7)
        edges = random_edges(rng, n, rng.randint(0, n * (n - 1)), 0, 9)
        src = rng.randrange(n)
        fw = floyd_warshall(n, edges)
        assert dijkstra(adjacency(n, edges), src) == fw[src]
        assert Solution().networkDelayTime(one_indexed(edges), n, src + 1) == delay_from(fw[src])


def test_find_cheapest_price_matches_brute():
    rng = random.Random(787)
    for _ in range(300):
        n = rng.randint(2, 5)
        flights = random_edges(rng, n, rng.randint(0, n * (n - 1)), 1, 9)
        src, dst = rng.sample(range(n), 2)
        k = rng.randrange(n)
        want = cheapest_price_brute(flights, src, dst, k)
        for method in CHEAPEST_PRICE_METHODS:
            assert method(n, flights, src, dst, k) == want


def test_minimum_effort_path_matches_brute():
    rng = random.Random(1631)
    for _ in range(300):
        rows, cols = rng.randint(1, 5), rng.randint(1, 5)
        heights = [[rng.randint(1, 10) for _ in range(cols)] for _ in range(rows)]
        assert Solution().minimumEffortPath(heights) == minimum_effort_by_threshold(heights)


def test_max_probability_matches_brute():
    rng = random.Random(1514)
    for _ in range(300):
        n = rng.randint(2, 7)
        edges = random_edges(rng, n, rng.randint(0, n * (n - 1) // 2), 0, 4, undirected=True)
        succ_prob = [w / 4 for _, _, w in edges]  # quarters, so routes often tie
        edges = [[u, v] for u, v, _ in edges]
        start, end = rng.sample(range(n), 2)
        assert Solution().maxProbability(n, edges, succ_prob, start, end) == pytest.approx(
            max_probability_brute(n, edges, succ_prob, start, end), abs=1e-12)


def test_mazes_match_brute():
    rng = random.Random(505)
    for _ in range(500):
        maze, open_cells = random_maze(rng, rng.randint(1, 4), rng.randint(1, 4), 0.3)
        if len(open_cells) < 2:
            continue
        a, b = rng.sample(open_cells, 2)
        dist, _ = maze_brute(maze, a, b, hole=False)
        assert Solution().shortestDistance(maze, a, b) == dist, (maze, a, b)
        _, path = maze_brute(maze, a, b, hole=True)
        assert Solution().findShortestWay(maze, a, b) == path, (maze, a, b)
        # maze_bfs checks the large mazes below, so check it here too
        assert maze_bfs(maze, a, b, hole=False)[0] == dist
        assert maze_bfs(maze, a, b, hole=True)[1] == path


# LeetCode's limits: 743 has n <= 100 and up to 6000 edges; 787 has n <= 100
# and up to n(n-1)/2 flights; 1514 has n <= 10^4 and up to 2*10^4 edges;
# 1631, 505 and 499 have grids up to 100 x 100.

def test_dijkstra_and_network_delay_dense_100_nodes():
    rng = random.Random(1)
    edges = random_edges(rng, 100, 6000, 0, 100)
    fw = floyd_warshall(100, edges)
    graph = adjacency(100, edges)
    for src in (0, 37, 99):
        assert dijkstra(graph, src) == fw[src]
        assert Solution().networkDelayTime(one_indexed(edges), 100, src + 1) == delay_from(fw[src])


@pytest.mark.parametrize("method", CHEAPEST_PRICE_METHODS)
def test_find_cheapest_price_tied_layers(method):
    # 2**49 routes of 50 flights (49 stops), all costing 50
    n, edges = layered_graph(49)
    flights = [[u, v, 1] for u, v in edges]
    assert method(n, flights, 0, n - 1, 49) == 50
    assert method(n, flights, 0, n - 1, 48) == -1


def test_find_cheapest_price_random_100_cities():
    rng = random.Random(2)
    flights = random_edges(rng, 100, 100 * 99 // 2, 1, 10_000)
    for k in (0, 1, 3, 10, 99):
        assert (Solution().findCheapestPrice(100, flights, 0, 99, k)
                == BellmanFordSolution().findCheapestPriceBellmanFord(100, flights, 0, 99, k)), k


def test_max_probability_tied_layers():
    n, edges = layered_graph(49)
    assert Solution().maxProbability(n, edges, [0.5] * len(edges), 0, n - 1) == 0.5 ** 50

    n, edges = layered_graph(4999)  # 10^4 nodes, 19996 edges
    assert Solution().maxProbability(n, edges, [1.0] * len(edges), 0, n - 1) == 1.0


def test_minimum_effort_path_100x100():
    rng = random.Random(3)
    heights = [[rng.randint(1, 10**6) for _ in range(100)] for _ in range(100)]
    assert Solution().minimumEffortPath(heights) == minimum_effort_by_threshold(heights)


def test_mazes_open_100x100():
    # Only the corners are stops; "dr" and "rd" both cover 198 cells.
    maze = [[0] * 100 for _ in range(100)]
    assert Solution().shortestDistance(maze, [0, 0], [99, 99]) == 198
    assert Solution().findShortestWay(maze, [0, 0], [99, 99]) == "dr"


def test_mazes_random_100x100():
    # A random cell is rarely a stop, so aim at one the ball can reach.
    rng = random.Random(5)
    for _ in range(3):
        maze, open_cells = random_maze(rng, 100, 100, 0.3)
        start = rng.choice(open_cells)
        stops = reachable_stops(maze, start)
        if not stops:
            continue
        target = rng.choice(stops)
        dist, _ = maze_bfs(maze, start, target, hole=False)
        assert dist > 0
        assert Solution().shortestDistance(maze, start, target) == dist
        _, path = maze_bfs(maze, start, target, hole=True)
        assert path != "impossible"
        assert Solution().findShortestWay(maze, start, target) == path
