//! Dijkstra, and the LeetCode problems solved with it: cheapest flights
//! within k stops, network delay time, path with minimum effort, path with
//! maximum probability, the maze II and the maze III

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/**
 * Dijkstra: shortest distances from src when no edge weight is negative
 *
 * graph[u] lists u's edges as (v, weight); an unreachable node's distance
 * is None.
 *
 * Pop the closest node not yet settled; its distance is final, because any
 * other route to it leaves the settled nodes through a node at least as
 * far away. Lazy deletion: push a node again each time its distance
 * improves, and skip a popped entry that costs more than dist[node].
 *
 * Other path costs work too, as long as extending a path never improves it:
 *    min-heap on the largest step along the path: 1631, 778
 *    max-heap on the smallest value along the path: 1102 (premium)
 *    max-heap on a product of probabilities: 1514
 *
 * Time: O(E log E), at most one push per edge
 * Space: O(V + E) for dist and the heap
 * translated from go/dsa/shortest_path/dijkstra.go (dijkstra)
 */
pub fn dijkstra(graph: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
    let mut dist = vec![None; graph.len()];
    dist[src] = Some(0);
    let mut heap = BinaryHeap::from([Reverse((0, src))]); // min-heap of (cost, node)

    while let Some(Reverse((cost, node))) = heap.pop() {
        // stale: dist[node] improved after this entry was pushed
        if dist[node].is_some_and(|d| cost > d) {
            continue;
        }

        for &(nei, weight) in &graph[node] {
            let new_cost = cost + weight;
            if dist[nei].is_none_or(|d| new_cost < d) {
                // push only an improvement
                dist[nei] = Some(new_cost);
                heap.push(Reverse((new_cost, nei)));
            }
        }
    }
    dist
}

pub struct Solution;

impl Solution {
    /**
     * 787. Cheapest Flights Within K Stops
     *
     * Find the cheapest price from src to dst with at most k stops, or -1.
     *
     * Dijkstra on (cost, city, stops): the heap pops the cheapest route
     * first, so the first time dst pops, its cost is the answer. A city
     * popped again with no fewer stops than before is skipped: the earlier
     * route cost no more and has at least as many flights left. Without that
     * skip, routes that tie are all expanded, and the work doubles with each
     * layer of a graph like 0 → {1,2} → {3,4} → ... → dst.
     *
     * Time: O(K·E·log(K·E)): a city is expanded at most K+1 times, with
     *     fewer stops each time, and each expansion pushes one state per flight
     * Space: O(N + K·E) for the graph, min_stops and the heap
     * translated from go/dsa/shortest_path/dijkstra.go
     */
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        let n = n as usize;
        let mut graph = vec![vec![]; n];
        for flight in &flights {
            graph[flight[0] as usize].push((flight[1] as usize, flight[2]));
        }

        // stops counts the flights taken so far: k stops allow k+1 flights
        let mut heap = BinaryHeap::from([Reverse((0, src as usize, 0))]); // (cost, city, stops)

        // min_stops[city] = fewest stops of any route expanded from city so far
        let mut min_stops = vec![i32::MAX; n];

        while let Some(Reverse((cost, city, stops))) = heap.pop() {
            if city == dst as usize {
                return cost;
            }

            // out of flights, or a route no dearer had no more stops
            if stops > k || stops >= min_stops[city] {
                continue;
            }
            min_stops[city] = stops;

            for &(next_city, price) in &graph[city] {
                if stops + 1 < min_stops[next_city] {
                    heap.push(Reverse((cost + price, next_city, stops + 1)));
                }
            }
        }
        -1
    }

    /**
     * 743. Network Delay Time
     *
     * Given a network of n nodes (1-indexed) and directed weighted edges in
     * `times` ([src, dst, weight]), find the minimum time for a signal sent
     * from node k to reach ALL nodes. Return -1 if any node is unreachable.
     *
     * Time: O(E log E): each edge triggers at most one push
     * Space: O(V + E) for dist, the adjacency list and the heap
     * translated from go/dsa/shortest_path/dijkstra.go
     */
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        let n = n as usize;
        let mut dist = vec![i32::MAX; n + 1];
        dist[k as usize] = 0;

        let mut adj_list = vec![vec![]; n + 1];
        for time in &times {
            adj_list[time[0] as usize].push((time[1] as usize, time[2]));
        }

        let mut heap = BinaryHeap::from([Reverse((0, k as usize))]); // (cost, node)
        while let Some(Reverse((cost, node))) = heap.pop() {
            if cost > dist[node] {
                continue;
            }

            for &(nei, weight) in &adj_list[node] {
                let new_cost = cost + weight;
                if new_cost < dist[nei] {
                    dist[nei] = new_cost;
                    heap.push(Reverse((new_cost, nei)));
                }
            }
        }

        match dist[1..].iter().max() {
            Some(&i32::MAX) | None => -1,
            Some(&delay) => delay,
        }
    }

    /**
     * 1631. Path With Minimum Effort
     *
     * A route's effort is the maximum absolute difference in heights between
     * two consecutive cells of the route. Find the least effort from the
     * top-left cell to the bottom-right one.
     *
     * Dijkstra where a path costs its largest step, not the sum of its steps:
     * a step never lowers that cost, so a cell's first pop is final.
     * dist[r][c] holds the least effort found so far to reach each cell.
     *
     * Time: O(mn log(mn)), at most four pushes per cell
     * Space: O(mn)
     * translated from go/dsa/shortest_path/dijkstra.go
     */
    pub fn minimum_effort_path(heights: Vec<Vec<i32>>) -> i32 {
        let (m, n) = (heights.len(), heights[0].len());
        let mut dist = vec![vec![i32::MAX; n]; m];
        dist[0][0] = 0;
        let mut heap = BinaryHeap::from([Reverse((0, 0, 0))]); // (effort, row, col)

        while let Some(Reverse((cost, row, col))) = heap.pop() {
            if cost > dist[row][col] {
                continue;
            }

            for (dr, dc) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                // a step off the top or left wraps to a huge index
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r >= m || c >= n {
                    continue;
                }

                let new_cost = cost.max((heights[r][c] - heights[row][col]).abs());
                if new_cost < dist[r][c] {
                    dist[r][c] = new_cost;
                    heap.push(Reverse((new_cost, r, c)));
                }
            }
        }

        dist[m - 1][n - 1]
    }

    /**
     * 1514. Path with Maximum Probability
     *
     * Find the path from start_node to end_node in an undirected graph whose
     * edges each succeed with a given probability, maximizing the product of
     * those probabilities; return 0 if there is no path.
     *
     * Dijkstra with a max-heap: multiplying by a probability never raises it,
     * so a node's first pop is final, just as a distance is with non-negative
     * weights. Record a node's probability when it is pushed and push only a
     * strict improvement, so routes that tie are never expanded twice.
     * BinaryHeap needs Ord, which f64 lacks, so Prob orders by total_cmp.
     *
     * Time: O(E log E), at most one push per edge direction
     * Space: O(V + E)
     * translated from go/dsa/shortest_path/dijkstra.go
     */
    pub fn max_probability(
        n: i32,
        edges: Vec<Vec<i32>>,
        succ_prob: Vec<f64>,
        start_node: i32,
        end_node: i32,
    ) -> f64 {
        struct Prob(f64);
        impl PartialEq for Prob {
            fn eq(&self, other: &Self) -> bool {
                self.cmp(other) == Ordering::Equal
            }
        }
        impl Eq for Prob {}
        impl PartialOrd for Prob {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Prob {
            fn cmp(&self, other: &Self) -> Ordering {
                self.0.total_cmp(&other.0)
            }
        }

        let n = n as usize;
        let mut graph = vec![vec![]; n];
        for (edge, &p) in edges.iter().zip(&succ_prob) {
            let (v1, v2) = (edge[0] as usize, edge[1] as usize);
            graph[v1].push((v2, p));
            graph[v2].push((v1, p));
        }

        let mut prob = vec![0.0; n];
        prob[start_node as usize] = 1.0;
        let mut heap = BinaryHeap::from([(Prob(1.0), start_node as usize)]); // max-heap

        while let Some((Prob(cur), node)) = heap.pop() {
            // stale: prob[node] improved after this entry was pushed
            if cur < prob[node] {
                continue;
            }

            for &(nei, p) in &graph[node] {
                let new_prob = cur * p;
                if new_prob > prob[nei] {
                    prob[nei] = new_prob;
                    heap.push((Prob(new_prob), nei));
                }
            }
        }

        prob[end_node as usize]
    }

    /**
     * 505. The Maze II
     *
     * A ball rolls in a maze until it hits a wall. Find the minimum distance
     * from start to destination, or -1 if unreachable.
     *
     * Dijkstra over the cells where the ball can stop: each roll is an edge
     * whose weight is the number of cells it crosses.
     *
     * Time: O(mn·(m+n+log(mn))): each cell is expanded once, its four rolls
     *     cross up to m+n cells, and it pushes up to four entries
     * Space: O(mn)
     * translated from go/dsa/shortest_path/dijkstra.go
     */
    pub fn shortest_distance(maze: Vec<Vec<i32>>, start: Vec<i32>, destination: Vec<i32>) -> i32 {
        let (rows, cols) = (maze.len(), maze[0].len());
        // off the top or left wraps to a huge index, so r < rows covers it
        let open = |r: usize, c: usize| r < rows && c < cols && maze[r][c] == 0;

        let mut dist = vec![vec![i32::MAX; cols]; rows];
        let (sr, sc) = (start[0] as usize, start[1] as usize);
        dist[sr][sc] = 0;
        let mut heap = BinaryHeap::from([Reverse((0, sr, sc))]); // (distance, row, col)

        while let Some(Reverse((d, r, c))) = heap.pop() {
            if d > dist[r][c] {
                continue;
            }
            for (dr, dc) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let (mut nr, mut nc, mut steps) = (r, c, 0);
                while open(nr.wrapping_add_signed(dr), nc.wrapping_add_signed(dc)) {
                    nr = nr.wrapping_add_signed(dr);
                    nc = nc.wrapping_add_signed(dc);
                    steps += 1;
                }
                if d + steps < dist[nr][nc] {
                    dist[nr][nc] = d + steps;
                    heap.push(Reverse((d + steps, nr, nc)));
                }
            }
        }

        match dist[destination[0] as usize][destination[1] as usize] {
            i32::MAX => -1,
            d => d,
        }
    }

    /**
     * 499. The Maze III
     *
     * Same rolling mechanic as Maze II, but the ball falls into a hole when it
     * passes through or lands on it. Return the lexicographically smallest
     * path string ('d','l','r','u') with minimum total distance, or
     * "impossible".
     *
     * Dijkstra on (distance, path) pairs, comparing distance first, then the
     * path string. Two routes reaching a cell at the same distance can't have
     * one path a prefix of the other, since every roll crosses at least one
     * cell. So appending the same rolls to both keeps their order, and
     * keeping only the best pair per cell is safe.
     *
     * Time: O(mn·(m+n) + mn·log(mn)·L), L the length of the longest path
     *     string compared
     * Space: O(mn·L) for the stored paths
     * translated from go/dsa/shortest_path/dijkstra.go
     */
    pub fn find_shortest_way(maze: Vec<Vec<i32>>, ball: Vec<i32>, hole: Vec<i32>) -> String {
        let (rows, cols) = (maze.len(), maze[0].len());
        // off the top or left wraps to a huge index, so r < rows covers it
        let open = |r: usize, c: usize| r < rows && c < cols && maze[r][c] == 0;
        let hole = (hole[0] as usize, hole[1] as usize);
        let (br, bc) = (ball[0] as usize, ball[1] as usize);

        // best[r][c] = best (distance, path) found so far to stop at (r, c)
        let mut best: Vec<Vec<Option<(i32, String)>>> = vec![vec![None; cols]; rows];
        best[br][bc] = Some((0, String::new()));
        let mut heap = BinaryHeap::from([Reverse((0, String::new(), br, bc))]);

        while let Some(Reverse((d, path, r, c))) = heap.pop() {
            if best[r][c]
                .as_ref()
                .is_some_and(|b| (d, &path) > (b.0, &b.1))
            {
                continue;
            }
            if (r, c) == hole {
                return path;
            }
            for (dr, dc, ch) in [(-1, 0, 'u'), (0, -1, 'l'), (0, 1, 'r'), (1, 0, 'd')] {
                let (mut nr, mut nc, mut steps) = (r, c, 0);
                while open(nr.wrapping_add_signed(dr), nc.wrapping_add_signed(dc)) {
                    nr = nr.wrapping_add_signed(dr);
                    nc = nc.wrapping_add_signed(dc);
                    steps += 1;
                    if (nr, nc) == hole {
                        break;
                    }
                }
                if steps == 0 {
                    continue;
                }
                let label = (d + steps, format!("{path}{ch}"));
                if best[nr][nc].as_ref().is_none_or(|b| label < *b) {
                    best[nr][nc] = Some(label.clone());
                    heap.push(Reverse((label.0, label.1, nr, nc)));
                }
            }
        }
        "impossible".to_string()
    }
}

/**
 * Tests: Go's cases from go/dsa/shortest_path/dijkstra_test.go, checks
 * against brute force (Floyd-Warshall, every route, threshold BFS, every
 * maze route) and LeetCode-size inputs. bellman_ford.rs's tests use the
 * helpers here, as Go's test files share theirs.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::shortest_path::bellman_ford::Solution as BellmanFord;
    use std::collections::{HashMap, HashSet, VecDeque};

    /// xorshift64, so the tests need no crate for randomness
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        pub(crate) fn between(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.below((hi - lo + 1) as u64) as i32
        }

        /// two different values below n
        fn pair(&mut self, n: usize) -> (usize, usize) {
            let a = self.below(n as u64) as usize;
            let b = self.below(n as u64 - 1) as usize;
            (a, if b >= a { b + 1 } else { b })
        }
    }

    /// count edges [u, v, w] with u != v, at most one per ordered pair (per
    /// unordered pair when undirected), and w in lo..=hi
    pub(crate) fn random_edges(
        rng: &mut Rng,
        n: usize,
        count: usize,
        lo: i32,
        hi: i32,
        undirected: bool,
    ) -> Vec<Vec<i32>> {
        let mut seen = HashSet::new();
        let mut edges = vec![];
        while edges.len() < count {
            let (u, v) = (rng.below(n as u64) as i32, rng.below(n as u64) as i32);
            if u == v || !seen.insert((u, v)) {
                continue;
            }
            if undirected {
                seen.insert((v, u));
            }
            edges.push(vec![u, v, rng.between(lo, hi)]);
        }
        edges
    }

    pub(crate) fn adjacency(n: usize, edges: &[Vec<i32>]) -> Vec<Vec<(usize, i64)>> {
        let mut graph = vec![vec![]; n];
        for e in edges {
            graph[e[0] as usize].push((e[1] as usize, i64::from(e[2])));
        }
        graph
    }

    /// All-pairs shortest distances over directed edges, None for no path.
    /// Negative edges are fine; d[v][v] < 0 puts v on a negative cycle.
    pub(crate) fn floyd_warshall(n: usize, edges: &[Vec<i32>]) -> Vec<Vec<Option<i64>>> {
        let mut d = vec![vec![None; n]; n];
        for (v, row) in d.iter_mut().enumerate() {
            row[v] = Some(0);
        }
        for e in edges {
            let (u, v, w) = (e[0] as usize, e[1] as usize, i64::from(e[2]));
            d[u][v] = Some(d[u][v].map_or(w, |old: i64| old.min(w)));
        }
        for m in 0..n {
            let row_m = d[m].clone();
            for row in &mut d {
                let Some(d_im) = row[m] else { continue };
                for (cell, &d_mj) in row.iter_mut().zip(&row_m) {
                    if let Some(d_mj) = d_mj
                        && cell.is_none_or(|old| d_im + d_mj < old)
                    {
                        *cell = Some(d_im + d_mj);
                    }
                }
            }
        }
        d
    }

    /// 743's answer from one Floyd-Warshall row
    fn delay_from(row: &[Option<i64>]) -> i32 {
        row.iter()
            .try_fold(0, |delay, d| d.map(|d| delay.max(d as i32)))
            .unwrap_or(-1)
    }

    fn one_indexed(edges: &[Vec<i32>]) -> Vec<Vec<i32>> {
        edges
            .iter()
            .map(|e| vec![e[0] + 1, e[1] + 1, e[2]])
            .collect()
    }

    /// Tries every route of at most k+1 flights.
    fn cheapest_price_brute(flights: &[Vec<i32>], src: i32, dst: i32, k: i32) -> i32 {
        fn fly(flights: &[Vec<i32>], city: i32, cost: i32, flown: i32, dst: i32, k: i32) -> i32 {
            if city == dst {
                return cost;
            }
            if flown == k + 1 {
                return i32::MAX;
            }
            flights
                .iter()
                .filter(|f| f[0] == city)
                .map(|f| fly(flights, f[1], cost + f[2], flown + 1, dst, k))
                .min()
                .unwrap_or(i32::MAX)
        }
        match fly(flights, src, 0, 0, dst, k) {
            i32::MAX => -1,
            best => best,
        }
    }

    const DIRS4: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    /// Binary-searches the steps in the grid for the smallest limit under
    /// which a BFS reaches the bottom-right cell.
    fn minimum_effort_by_threshold(heights: &[Vec<i32>]) -> i32 {
        let (m, n) = (heights.len(), heights[0].len());
        let mut steps = vec![0];
        for r in 0..m {
            for c in 0..n {
                if r + 1 < m {
                    steps.push((heights[r + 1][c] - heights[r][c]).abs());
                }
                if c + 1 < n {
                    steps.push((heights[r][c + 1] - heights[r][c]).abs());
                }
            }
        }
        steps.sort_unstable();
        steps.dedup();
        let reaches = |limit: i32| {
            let mut seen = vec![vec![false; n]; m];
            seen[0][0] = true;
            let mut queue = VecDeque::from([(0, 0)]);
            while let Some((r, c)) = queue.pop_front() {
                for (dr, dc) in DIRS4 {
                    let (nr, nc) = (
                        usize::wrapping_add_signed(r, dr),
                        usize::wrapping_add_signed(c, dc),
                    );
                    if nr < m
                        && nc < n
                        && !seen[nr][nc]
                        && (heights[nr][nc] - heights[r][c]).abs() <= limit
                    {
                        seen[nr][nc] = true;
                        queue.push_back((nr, nc));
                    }
                }
            }
            seen[m - 1][n - 1]
        };
        steps[steps.partition_point(|&limit| !reaches(limit))]
    }

    /// Tries every simple path: a cycle can only lower a product.
    fn max_probability_brute(
        n: usize,
        edges: &[Vec<i32>],
        succ_prob: &[f64],
        start: usize,
        end: usize,
    ) -> f64 {
        fn walk(
            node: usize,
            prob: f64,
            end: usize,
            adj: &[Vec<(usize, f64)>],
            on_path: &mut [bool],
        ) -> f64 {
            if node == end {
                return prob;
            }
            on_path[node] = true;
            let mut best = 0.0_f64;
            for &(next, p) in &adj[node] {
                if !on_path[next] {
                    best = best.max(walk(next, prob * p, end, adj, on_path));
                }
            }
            on_path[node] = false;
            best
        }
        let mut adj = vec![vec![]; n];
        for (e, &p) in edges.iter().zip(succ_prob) {
            adj[e[0] as usize].push((e[1] as usize, p));
            adj[e[1] as usize].push((e[0] as usize, p));
        }
        walk(start, 1.0, end, &adj, &mut vec![false; n])
    }

    /// Node 0 links to a pair of nodes, each pair to both nodes of the next,
    /// and the last pair to node n-1: 2^layers routes that tie, over
    /// 4*layers edges.
    fn layered_graph(layers: i32) -> (i32, Vec<Vec<i32>>) {
        let n = 2 * layers + 2;
        let mut edges = vec![vec![0, 1], vec![0, 2]];
        for layer in 1..layers {
            let (a, b) = (2 * layer - 1, 2 * layer);
            edges.extend([
                vec![a, a + 2],
                vec![a, b + 2],
                vec![b, a + 2],
                vec![b, b + 2],
            ]);
        }
        edges.extend([vec![n - 3, n - 1], vec![n - 2, n - 1]]);
        (n, edges)
    }

    const MOVES: [(isize, isize, char); 4] = [(1, 0, 'd'), (0, -1, 'l'), (0, 1, 'r'), (-1, 0, 'u')];
    type Cell = (usize, usize);

    fn step(maze: &[Vec<i32>], (r, c): Cell, (dr, dc): (isize, isize)) -> Option<Cell> {
        let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
        (nr < maze.len() && nc < maze[0].len() && maze[nr][nc] == 0).then_some((nr, nc))
    }

    /// Tries every route that never stops twice on one cell (a repeat only
    /// adds distance); returns the least distance to target and the smallest
    /// path at that distance. With hole set, the ball stops on target
    /// mid-roll (499); without it, only a wall stops it (505).
    fn maze_brute(maze: &[Vec<i32>], start: Cell, target: Cell, hole: bool) -> (i32, String) {
        struct Search<'a> {
            maze: &'a [Vec<i32>],
            target: Cell,
            hole: bool,
            stopped: HashSet<Cell>,
            path: String,
            best: Option<(i32, String)>,
        }

        impl Search<'_> {
            fn roll(&mut self, cell: Cell, dist: i32) {
                if cell == self.target {
                    if self
                        .best
                        .as_ref()
                        .is_none_or(|b| (dist, &self.path) < (b.0, &b.1))
                    {
                        self.best = Some((dist, self.path.clone()));
                    }
                    return;
                }
                self.stopped.insert(cell);
                for (dr, dc, ch) in MOVES {
                    let (mut at, mut steps) = (cell, 0);
                    while let Some(next) = step(self.maze, at, (dr, dc)) {
                        (at, steps) = (next, steps + 1);
                        if self.hole && at == self.target {
                            break;
                        }
                    }
                    if steps > 0 && !self.stopped.contains(&at) {
                        self.path.push(ch);
                        self.roll(at, dist + steps);
                        self.path.pop();
                    }
                }
                self.stopped.remove(&cell);
            }
        }

        let mut search = Search {
            maze,
            target,
            hole,
            stopped: HashSet::new(),
            path: String::new(),
            best: None,
        };
        search.roll(start, 0);
        search.best.unwrap_or((-1, "impossible".to_string()))
    }

    /// Moves the ball one cell per step, so every step costs 1 and a BFS by
    /// layers finds the least distance. A state is a cell and the direction
    /// the ball rolls in, or None when still; each layer keeps the smallest
    /// path per state. Same results as maze_brute, fast enough for 100 x 100.
    fn maze_bfs(maze: &[Vec<i32>], start: Cell, target: Cell, hole: bool) -> (i32, String) {
        type State = (Cell, Option<usize>);
        let arrive = |cell: Cell, dir: usize| -> State {
            let (dr, dc, _) = MOVES[dir];
            if (hole && cell == target) || step(maze, cell, (dr, dc)).is_none() {
                (cell, None)
            } else {
                (cell, Some(dir))
            }
        };
        let goal = (target, None);
        let mut seen = HashSet::from([(start, None)]);
        let mut layer: HashMap<State, String> = HashMap::from([((start, None), String::new())]);
        let mut dist = 0;
        while !layer.is_empty() {
            if let Some(path) = layer.get(&goal) {
                return (dist, path.clone());
            }
            let mut next: HashMap<State, String> = HashMap::new();
            for ((cell, dir), path) in layer {
                let moves: Vec<(usize, String)> = match dir {
                    Some(d) => vec![(d, path)],
                    None => (0..4)
                        .filter(|&d| step(maze, cell, (MOVES[d].0, MOVES[d].1)).is_some())
                        .map(|d| (d, format!("{path}{}", MOVES[d].2)))
                        .collect(),
                };
                for (d, new_path) in moves {
                    let to =
                        step(maze, cell, (MOVES[d].0, MOVES[d].1)).expect("open, checked above");
                    let s = arrive(to, d);
                    if let Some(old) = next.get_mut(&s) {
                        if new_path < *old {
                            *old = new_path;
                        }
                    } else if seen.insert(s) {
                        next.insert(s, new_path);
                    }
                }
            }
            layer = next;
            dist += 1;
        }
        (-1, "impossible".to_string())
    }

    /// The cells other than start where the ball can come to rest.
    fn reachable_stops(maze: &[Vec<i32>], start: Cell) -> Vec<Cell> {
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        let mut stops = vec![];
        while let Some(cell) = queue.pop_front() {
            for (dr, dc, _) in MOVES {
                let mut at = cell;
                while let Some(next) = step(maze, at, (dr, dc)) {
                    at = next;
                }
                if seen.insert(at) {
                    queue.push_back(at);
                    stops.push(at);
                }
            }
        }
        stops
    }

    /// A rows x cols maze with walls at wall_percent percent, and its open cells.
    fn random_maze(
        rng: &mut Rng,
        rows: usize,
        cols: usize,
        wall_percent: u64,
    ) -> (Vec<Vec<i32>>, Vec<Cell>) {
        let maze: Vec<Vec<i32>> = (0..rows)
            .map(|_| {
                (0..cols)
                    .map(|_| i32::from(rng.below(100) < wall_percent))
                    .collect()
            })
            .collect();
        let open = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .filter(|&(r, c)| maze[r][c] == 0)
            .collect();
        (maze, open)
    }

    fn cell_vec((r, c): Cell) -> Vec<i32> {
        vec![r as i32, c as i32]
    }

    type Cheapest = fn(i32, Vec<Vec<i32>>, i32, i32, i32) -> i32;
    const CHEAPEST: [(&str, Cheapest); 2] = [
        ("find_cheapest_price", Solution::find_cheapest_price),
        (
            "find_cheapest_price_bellman_ford",
            BellmanFord::find_cheapest_price_bellman_ford,
        ),
    ];

    fn grid<const N: usize>(rows: &[[i32; N]]) -> Vec<Vec<i32>> {
        rows.iter().map(|r| r.to_vec()).collect()
    }

    #[test]
    fn dijkstra_cases() {
        type Graph = Vec<Vec<(usize, i64)>>;
        let cases: [(&str, Graph, usize, Vec<Option<i64>>); 10] = [
            ("single_node", vec![vec![]], 0, vec![Some(0)]),
            (
                "two_nodes_direct",
                vec![vec![(1, 5)], vec![]],
                0,
                vec![Some(0), Some(5)],
            ),
            (
                "diamond_graph",
                vec![vec![(1, 1), (2, 4)], vec![(3, 2)], vec![(3, 1)], vec![]],
                0,
                vec![Some(0), Some(1), Some(4), Some(3)],
            ),
            (
                "stale_entry_pruned",
                vec![vec![(1, 1), (1, 10)], vec![]],
                0,
                vec![Some(0), Some(1)],
            ),
            (
                "unreachable_node",
                vec![vec![(1, 3)], vec![], vec![]],
                0,
                vec![Some(0), Some(3), None],
            ),
            (
                "non_zero_src",
                vec![vec![(1, 7)], vec![(3, 2)], vec![(0, 10), (1, 4)], vec![]],
                2,
                vec![Some(10), Some(4), Some(0), Some(6)],
            ),
            (
                "cycle_no_infinite_loop",
                vec![vec![(1, 1)], vec![(2, 2)], vec![(0, 1)]],
                0,
                vec![Some(0), Some(1), Some(3)],
            ),
            (
                "equal_cost_paths",
                vec![vec![(1, 1), (2, 3)], vec![(2, 2)], vec![]],
                0,
                vec![Some(0), Some(1), Some(3)],
            ),
            (
                "linear_chain",
                vec![
                    vec![(1, 5)],
                    vec![(2, 5)],
                    vec![(3, 5)],
                    vec![(4, 5)],
                    vec![],
                ],
                0,
                vec![Some(0), Some(5), Some(10), Some(15), Some(20)],
            ),
            (
                "dense_graph_multiple_relaxations",
                vec![
                    vec![(1, 10), (2, 3)],
                    vec![(3, 2)],
                    vec![(1, 4), (3, 8)],
                    vec![],
                ],
                0,
                vec![Some(0), Some(7), Some(3), Some(9)],
            ),
        ];
        for (name, graph, src, want) in cases {
            assert_eq!(dijkstra(&graph, src), want, "{name}");
        }
    }

    /// (name, n, flights, src, dst, k, want)
    type CheapestCase = (&'static str, i32, &'static [[i32; 3]], i32, i32, i32, i32);

    #[test]
    fn find_cheapest_price() {
        let cases: [CheapestCase; 13] = [
            (
                "leetcode_example1",
                4,
                &[
                    [0, 1, 100],
                    [1, 2, 100],
                    [2, 0, 100],
                    [1, 3, 600],
                    [2, 3, 200],
                ],
                0,
                3,
                1,
                700,
            ),
            (
                "leetcode_example2",
                3,
                &[[0, 1, 100], [1, 2, 100], [0, 2, 500]],
                0,
                2,
                1,
                200,
            ),
            (
                "leetcode_example3_direct_only",
                3,
                &[[0, 1, 100], [1, 2, 100], [0, 2, 500]],
                0,
                2,
                0,
                500,
            ),
            ("no_path", 3, &[[0, 1, 100]], 0, 2, 1, -1),
            ("direct_flight", 2, &[[0, 1, 50]], 0, 1, 0, 50),
            (
                "k_limits_cheaper_route",
                4,
                &[[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 100]],
                0,
                3,
                1,
                100,
            ),
            (
                "dearer_route_with_as_many_stops_is_skipped",
                5,
                &[[0, 2, 1], [0, 3, 1], [2, 1, 1], [3, 1, 5], [1, 4, 1]],
                0,
                4,
                2,
                3,
            ),
            (
                "k_larger_than_needed",
                3,
                &[[0, 1, 100], [1, 2, 100], [0, 2, 500]],
                0,
                2,
                2,
                200,
            ),
            (
                "cycle_in_flight_graph",
                3,
                &[[0, 1, 10], [1, 2, 20], [2, 1, 5]],
                0,
                2,
                2,
                30,
            ),
            (
                "cheaper_path_needs_one_more_stop",
                4,
                &[[0, 1, 1], [1, 2, 4], [2, 3, 5], [0, 3, 100]],
                0,
                3,
                1,
                100,
            ),
            (
                "k_exactly_enough_for_cheapest",
                4,
                &[[0, 1, 1], [1, 2, 4], [2, 3, 5], [0, 3, 100]],
                0,
                3,
                2,
                10,
            ),
            (
                "k_zero_no_direct_flight",
                3,
                &[[0, 1, 50], [1, 2, 50]],
                0,
                2,
                0,
                -1,
            ),
            (
                "multiple_routes_pick_cheapest_within_k",
                4,
                &[[0, 1, 10], [1, 3, 5], [0, 2, 3], [2, 3, 5]],
                0,
                3,
                1,
                8,
            ),
        ];
        for (method, f) in CHEAPEST {
            for (name, n, flights, src, dst, k, want) in cases {
                assert_eq!(f(n, grid(flights), src, dst, k), want, "{method} {name}");
            }
        }
    }

    #[test]
    fn network_delay_time() {
        let cases: [(&[[i32; 3]], i32, i32, i32); 10] = [
            (&[[2, 1, 1], [2, 3, 1], [3, 4, 1]], 4, 2, 2),
            (&[[1, 2, 1]], 2, 1, 1),
            (&[], 1, 1, 0),
            (&[[1, 2, 1]], 3, 1, -1),
            (&[[2, 3, 5]], 3, 1, -1),
            (&[[1, 2, 5], [1, 3, 3], [1, 4, 8]], 4, 1, 8),
            (&[[1, 2, 1], [2, 3, 1], [1, 3, 10]], 3, 1, 2),
            (&[[1, 2, 1], [2, 3, 1], [3, 4, 1], [4, 5, 1]], 5, 1, 4),
            (&[[1, 2, 1], [2, 3, 1]], 3, 3, -1),
            (&[[1, 2, 1], [2, 3, 1], [3, 1, 1]], 3, 1, 2),
        ];
        for (times, n, k, want) in cases {
            assert_eq!(
                Solution::network_delay_time(grid(times), n, k),
                want,
                "{times:?} n={n} k={k}"
            );
        }
    }

    #[test]
    fn minimum_effort_path() {
        let cases: [(Vec<Vec<i32>>, i32); 12] = [
            (vec![vec![5]], 0),
            (vec![vec![1, 5]], 4),
            (vec![vec![1], vec![5]], 4),
            (grid(&[[3, 3, 3], [3, 3, 3], [3, 3, 3]]), 0),
            (grid(&[[1, 2, 2], [3, 8, 2], [5, 3, 5]]), 2),
            (grid(&[[1, 2, 3], [3, 8, 4], [5, 3, 5]]), 1),
            (
                grid(&[
                    [1, 2, 1, 1, 1],
                    [1, 2, 1, 2, 1],
                    [1, 2, 1, 2, 1],
                    [1, 2, 1, 2, 1],
                    [1, 1, 1, 2, 1],
                ]),
                0,
            ),
            (grid(&[[1, 10], [2, 3]]), 1),
            (grid(&[[1, 2, 10], [1, 1, 1]]), 0),
            (vec![vec![1, 3, 1, 4]], 3),
            (grid(&[[1, 1, 1], [5, 5, 1], [5, 5, 1]]), 0),
            (grid(&[[1, 100], [100, 1]]), 99),
        ];
        for (heights, want) in cases {
            assert_eq!(
                Solution::minimum_effort_path(heights.clone()),
                want,
                "{heights:?}"
            );
        }
    }

    /// (n, edges, succ_prob, start, end, want)
    type ProbabilityCase = (i32, &'static [[i32; 2]], &'static [f64], i32, i32, f64);

    #[test]
    fn max_probability() {
        let cases: [ProbabilityCase; 7] = [
            (3, &[[0, 1], [1, 2], [0, 2]], &[0.5, 0.5, 0.2], 0, 2, 0.25),
            (3, &[[0, 1], [1, 2], [0, 2]], &[0.5, 0.5, 0.3], 0, 2, 0.3),
            (3, &[[0, 1]], &[0.5], 0, 2, 0.0),
            (2, &[[0, 1]], &[0.8], 0, 1, 0.8),
            (2, &[[0, 1]], &[0.0], 0, 1, 0.0),
            (3, &[[0, 1], [1, 2], [0, 2]], &[0.9, 0.9, 0.5], 0, 2, 0.81),
            (4, &[[0, 1], [2, 3]], &[0.5, 0.5], 0, 3, 0.0),
        ];
        for (n, edges, succ_prob, start, end, want) in cases {
            let got = Solution::max_probability(n, grid(edges), succ_prob.to_vec(), start, end);
            assert!(
                (got - want).abs() < 1e-9,
                "{edges:?} {succ_prob:?}: got {got}, want {want}"
            );
        }
    }

    const MAZE_1: [[i32; 5]; 5] = [
        [0, 0, 1, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 1, 0],
        [1, 1, 0, 1, 1],
        [0, 0, 0, 0, 0],
    ];
    const MAZE_2: [[i32; 5]; 5] = [
        [0, 0, 0, 0, 0],
        [1, 1, 0, 0, 1],
        [0, 0, 0, 0, 0],
        [0, 1, 0, 0, 1],
        [0, 1, 0, 0, 0],
    ];
    /// (maze, start, target, want)
    type MazeCase<T> = (Vec<Vec<i32>>, [i32; 2], [i32; 2], T);

    const RING: [[i32; 3]; 3] = [[0, 0, 0], [0, 1, 0], [0, 0, 0]];

    #[test]
    fn shortest_distance() {
        let cases: [MazeCase<i32>; 7] = [
            (grid(&MAZE_1), [0, 4], [4, 4], 12),
            (grid(&MAZE_1), [0, 4], [3, 2], -1),
            (grid(&MAZE_2), [4, 3], [0, 1], -1),
            (vec![vec![0; 5]], [0, 0], [0, 4], 4),
            (grid(&RING), [0, 0], [1, 2], -1),
            (grid(&RING), [0, 0], [2, 2], 4),
            (
                grid(&[[0, 0, 0, 0, 0], [0, 1, 1, 1, 0], [0, 0, 0, 0, 0]]),
                [0, 0],
                [2, 4],
                6,
            ),
        ];
        for (maze, start, destination, want) in cases {
            assert_eq!(
                Solution::shortest_distance(maze.clone(), start.to_vec(), destination.to_vec()),
                want,
                "{maze:?} {start:?} -> {destination:?}"
            );
        }
    }

    #[test]
    fn find_shortest_way() {
        let cases: [MazeCase<&str>; 5] = [
            (grid(&MAZE_2), [4, 3], [0, 1], "lul"),
            (grid(&MAZE_2), [4, 3], [3, 0], "impossible"),
            (vec![vec![0; 5]], [0, 0], [0, 2], "r"),
            (grid(&RING), [2, 0], [0, 2], "ru"),
            (
                grid(&[[0, 0, 0], [1, 0, 0], [0, 0, 0]]),
                [0, 0],
                [2, 2],
                "rd",
            ),
        ];
        for (maze, ball, hole, want) in cases {
            assert_eq!(
                Solution::find_shortest_way(maze.clone(), ball.to_vec(), hole.to_vec()),
                want,
                "{maze:?} {ball:?} -> {hole:?}"
            );
        }
    }

    #[test]
    fn dijkstra_matches_floyd_warshall() {
        let mut rng = Rng(743);
        for _ in 0..500 {
            let n = rng.between(1, 7) as usize;
            let count = rng.below((n * (n - 1) + 1) as u64) as usize;
            let edges = random_edges(&mut rng, n, count, 0, 9, false);
            let src = rng.below(n as u64) as usize;
            let fw = floyd_warshall(n, &edges);
            assert_eq!(
                dijkstra(&adjacency(n, &edges), src),
                fw[src],
                "{edges:?} from {src}"
            );
            assert_eq!(
                Solution::network_delay_time(one_indexed(&edges), n as i32, src as i32 + 1),
                delay_from(&fw[src]),
                "{edges:?} from {src}"
            );
        }
    }

    #[test]
    fn find_cheapest_price_matches_brute() {
        let mut rng = Rng(787);
        for _ in 0..500 {
            let n = rng.between(2, 6) as usize;
            let count = rng.below((n * (n - 1) + 1) as u64) as usize;
            let flights = random_edges(&mut rng, n, count, 1, 9, false);
            let (src, dst) = rng.pair(n);
            let k = rng.below(n as u64) as i32;
            let want = cheapest_price_brute(&flights, src as i32, dst as i32, k);
            for (method, f) in CHEAPEST {
                assert_eq!(
                    f(n as i32, flights.clone(), src as i32, dst as i32, k),
                    want,
                    "{method} {flights:?}"
                );
            }
        }
    }

    #[test]
    fn minimum_effort_path_matches_brute() {
        let mut rng = Rng(1631);
        for _ in 0..500 {
            let (rows, cols) = (rng.between(1, 5), rng.between(1, 5));
            let heights: Vec<Vec<i32>> = (0..rows)
                .map(|_| (0..cols).map(|_| rng.between(1, 10)).collect())
                .collect();
            assert_eq!(
                Solution::minimum_effort_path(heights.clone()),
                minimum_effort_by_threshold(&heights),
                "{heights:?}"
            );
        }
    }

    #[test]
    fn max_probability_matches_brute() {
        let mut rng = Rng(1514);
        for _ in 0..500 {
            let n = rng.between(2, 7) as usize;
            let count = rng.below((n * (n - 1) / 2 + 1) as u64) as usize;
            let weighted = random_edges(&mut rng, n, count, 0, 4, true);
            // quarters, so routes often tie
            let succ_prob: Vec<f64> = weighted.iter().map(|e| f64::from(e[2]) / 4.0).collect();
            let edges: Vec<Vec<i32>> = weighted.iter().map(|e| e[..2].to_vec()).collect();
            let (start, end) = rng.pair(n);
            let got = Solution::max_probability(
                n as i32,
                edges.clone(),
                succ_prob.clone(),
                start as i32,
                end as i32,
            );
            let want = max_probability_brute(n, &edges, &succ_prob, start, end);
            assert!(
                (got - want).abs() < 1e-12,
                "{edges:?} {succ_prob:?}: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn mazes_match_brute() {
        let mut rng = Rng(505);
        for _ in 0..1000 {
            let (rows, cols) = (rng.between(1, 4) as usize, rng.between(1, 4) as usize);
            let (maze, open) = random_maze(&mut rng, rows, cols, 30);
            if open.len() < 2 {
                continue;
            }
            let (i, j) = rng.pair(open.len());
            let (a, b) = (open[i], open[j]);
            let (dist, _) = maze_brute(&maze, a, b, false);
            assert_eq!(
                Solution::shortest_distance(maze.clone(), cell_vec(a), cell_vec(b)),
                dist,
                "{maze:?} {a:?} {b:?}"
            );
            let (_, path) = maze_brute(&maze, a, b, true);
            assert_eq!(
                Solution::find_shortest_way(maze.clone(), cell_vec(a), cell_vec(b)),
                path,
                "{maze:?} {a:?} {b:?}"
            );
            // maze_bfs checks the large mazes below, so check it here too
            assert_eq!(maze_bfs(&maze, a, b, false).0, dist);
            assert_eq!(maze_bfs(&maze, a, b, true).1, path);
        }
    }

    // LeetCode's limits: 743 has n <= 100 and up to 6000 edges; 787 has
    // n <= 100 and up to n(n-1)/2 flights; 1514 has n <= 10^4 and up to
    // 2*10^4 edges; 1631, 505 and 499 have grids up to 100 x 100.

    #[test]
    fn dijkstra_and_network_delay_dense_100_nodes() {
        let mut rng = Rng(1);
        let edges = random_edges(&mut rng, 100, 6000, 0, 100, false);
        let fw = floyd_warshall(100, &edges);
        let graph = adjacency(100, &edges);
        for src in [0, 37, 99] {
            assert_eq!(dijkstra(&graph, src), fw[src]);
            assert_eq!(
                Solution::network_delay_time(one_indexed(&edges), 100, src as i32 + 1),
                delay_from(&fw[src])
            );
        }
    }

    #[test]
    fn find_cheapest_price_tied_layers() {
        // 2^49 routes of 50 flights (49 stops), all costing 50
        let (n, edges) = layered_graph(49);
        let flights: Vec<Vec<i32>> = edges.iter().map(|e| vec![e[0], e[1], 1]).collect();
        for (method, f) in CHEAPEST {
            assert_eq!(f(n, flights.clone(), 0, n - 1, 49), 50, "{method}");
            assert_eq!(f(n, flights.clone(), 0, n - 1, 48), -1, "{method}");
        }
    }

    #[test]
    fn find_cheapest_price_random_100_cities() {
        let mut rng = Rng(2);
        let flights = random_edges(&mut rng, 100, 100 * 99 / 2, 1, 10_000, false);
        for k in [0, 1, 3, 10, 99] {
            assert_eq!(
                Solution::find_cheapest_price(100, flights.clone(), 0, 99, k),
                BellmanFord::find_cheapest_price_bellman_ford(100, flights.clone(), 0, 99, k),
                "k={k}"
            );
        }
    }

    #[test]
    fn max_probability_tied_layers() {
        let (n, edges) = layered_graph(49);
        let half = vec![0.5; edges.len()];
        assert_eq!(
            Solution::max_probability(n, edges, half, 0, n - 1),
            0.5_f64.powi(50)
        );

        let (n, edges) = layered_graph(4999); // 10^4 nodes, 19996 edges
        let sure = vec![1.0; edges.len()];
        assert_eq!(Solution::max_probability(n, edges, sure, 0, n - 1), 1.0);
    }

    #[test]
    fn minimum_effort_path_100x100() {
        let mut rng = Rng(3);
        let heights: Vec<Vec<i32>> = (0..100)
            .map(|_| (0..100).map(|_| rng.between(1, 1_000_000)).collect())
            .collect();
        assert_eq!(
            Solution::minimum_effort_path(heights.clone()),
            minimum_effort_by_threshold(&heights)
        );
    }

    #[test]
    fn mazes_open_100x100() {
        // Only the corners are stops; "dr" and "rd" both cover 198 cells.
        let maze = vec![vec![0; 100]; 100];
        assert_eq!(
            Solution::shortest_distance(maze.clone(), vec![0, 0], vec![99, 99]),
            198
        );
        assert_eq!(
            Solution::find_shortest_way(maze, vec![0, 0], vec![99, 99]),
            "dr"
        );
    }

    #[test]
    fn mazes_random_100x100() {
        // A random cell is rarely a stop, so aim at one the ball can reach.
        let mut rng = Rng(5);
        for _ in 0..3 {
            let (maze, open) = random_maze(&mut rng, 100, 100, 30);
            let start = open[rng.below(open.len() as u64) as usize];
            let stops = reachable_stops(&maze, start);
            if stops.is_empty() {
                continue;
            }
            let target = stops[rng.below(stops.len() as u64) as usize];
            let (dist, _) = maze_bfs(&maze, start, target, false);
            assert!(dist > 0);
            assert_eq!(
                Solution::shortest_distance(maze.clone(), cell_vec(start), cell_vec(target)),
                dist
            );
            let (_, path) = maze_bfs(&maze, start, target, true);
            assert_ne!(path, "impossible");
            assert_eq!(
                Solution::find_shortest_way(maze.clone(), cell_vec(start), cell_vec(target)),
                path
            );
        }
    }
}
