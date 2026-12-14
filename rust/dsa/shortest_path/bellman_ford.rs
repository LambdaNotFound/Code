//! Bellman-Ford, and LeetCode 787 cheapest flights within k stops solved with it

/// bellman_ford's error: a negative cycle is reachable from src.
#[derive(Debug, PartialEq, Eq)]
pub struct NegativeCycle;

/**
 * Bellman-Ford, relax all edges V-1 times
 *
 * graph[u] lists u's edges as (v, weight). Returns each node's distance,
 * None when unreachable, or NegativeCycle.
 *
 * Handles negative edge weights — unlike Dijkstra which requires non-negative weights.
 * Detects negative-weight cycles: if a Vth relaxation round still improves any distance,
 * a negative cycle is reachable from src.
 *
 * Compared to Dijkstra:
 *    Dijkstra  O(E log E) time, O(V + E) space — greedy, non-negative weights only
 *    Bellman-Ford  O(V·E) time, O(V) space    — DP, handles negative weights + cycle detection
 *
 * When to prefer Bellman-Ford over Dijkstra:
 *    - Graph has negative edge weights
 *    - Need to detect a negative-weight cycle
 *    - K-step constraint (e.g. LC 787) — fix exactly K rounds of relaxation
 *
 * translated from go/dsa/shortest_path/bellman_ford.go (bellmanFord)
 */
pub fn bellman_ford(
    graph: &[Vec<(usize, i64)>],
    src: usize,
) -> Result<Vec<Option<i64>>, NegativeCycle> {
    let n = graph.len();
    let mut dist = vec![None; n];
    dist[src] = Some(0);

    // Relax all edges V-1 times.
    // After round i, dist[v] holds the shortest path using at most i+1 edges.
    for _ in 1..n {
        let mut updated = false;
        for (node, edges) in graph.iter().enumerate() {
            let Some(d) = dist[node] else {
                continue; // unreachable: nothing to relax from
            };
            for &(nei, weight) in edges {
                if dist[nei].is_none_or(|cur| d + weight < cur) {
                    dist[nei] = Some(d + weight);
                    updated = true;
                }
            }
        }
        if !updated {
            break; // early exit: stable — no further improvement possible
        }
    }

    // Vth round: if any distance still improves, a negative cycle is reachable.
    for (node, edges) in graph.iter().enumerate() {
        let Some(d) = dist[node] else { continue };
        if edges
            .iter()
            .any(|&(nei, weight)| dist[nei].is_none_or(|cur| d + weight < cur))
        {
            return Err(NegativeCycle);
        }
    }

    Ok(dist)
}

pub struct Solution;

impl Solution {
    /**
     * 787. Cheapest Flights Within K Stops — Bellman-Ford variant
     *
     * Run exactly K+1 relaxation rounds (src counts as 0 stops, so K stops = K+1 edges).
     * Snapshot the previous round's dist before each pass so updates within a single round
     * don't chain — this enforces the "at most one new edge per round" invariant.
     *
     * Time:  O(K · E)   — K+1 rounds, each scanning all E edges
     * Space: O(V)       — dist + one snapshot copy
     * translated from go/dsa/shortest_path/bellman_ford.go
     */
    pub fn find_cheapest_price_bellman_ford(
        n: i32,
        flights: Vec<Vec<i32>>,
        src: i32,
        dst: i32,
        k: i32,
    ) -> i32 {
        let mut dist = vec![i32::MAX; n as usize];
        dist[src as usize] = 0;

        for _ in 0..=k {
            let prev = dist.clone(); // snapshot: only extend paths found in prior rounds
            for flight in &flights {
                let (from, to, price) = (flight[0] as usize, flight[1] as usize, flight[2]);
                if prev[from] != i32::MAX && prev[from] + price < dist[to] {
                    dist[to] = prev[from] + price;
                }
            }
        }

        match dist[dst as usize] {
            i32::MAX => -1,
            d => d,
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/shortest_path/bellman_ford_test.go, a check
 * against Floyd-Warshall with negative weights, and a LeetCode-size graph.
 * 787's Bellman-Ford version is tested beside the Dijkstra one in
 * dijkstra.rs, which also holds the helpers used here.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortest_path::dijkstra::tests::{Rng, adjacency, floyd_warshall, random_edges};

    #[test]
    fn bellman_ford_cases() {
        type Graph = Vec<Vec<(usize, i64)>>;
        type Distances = Result<Vec<Option<i64>>, NegativeCycle>;
        let cases: [(&str, Graph, usize, Distances); 8] = [
            ("single_node", vec![vec![]], 0, Ok(vec![Some(0)])),
            (
                // 0→2 costs 5 directly; 0→1→2 costs 4 + (-3) = 1
                "negative_edge_beats_direct",
                vec![vec![(1, 4), (2, 5)], vec![(2, -3)], vec![]],
                0,
                Ok(vec![Some(0), Some(4), Some(1)]),
            ),
            (
                "unreachable_node",
                vec![vec![(1, 2)], vec![], vec![(0, 1)]],
                0,
                Ok(vec![Some(0), Some(2), None]),
            ),
            (
                // 2→0 costs -2; 2→0→1 costs -1, beating 2→1 at 3
                "non_zero_src",
                vec![vec![(1, 1)], vec![], vec![(0, -2), (1, 3)]],
                2,
                Ok(vec![Some(-2), Some(-1), Some(0)]),
            ),
            (
                // 3→2→1→0: scanning nodes 0..3, each round settles one more
                // node, so all V-1 = 3 rounds are needed
                "chain_against_scan_order_needs_all_rounds",
                vec![vec![], vec![(0, 1)], vec![(1, 1)], vec![(2, 1)]],
                3,
                Ok(vec![Some(3), Some(2), Some(1), Some(0)]),
            ),
            (
                // 1→2→1 sums to 0
                "zero_weight_cycle_is_not_negative",
                vec![vec![(1, 1)], vec![(2, -1)], vec![(1, 1)]],
                0,
                Ok(vec![Some(0), Some(1), Some(0)]),
            ),
            (
                // 1→2→1 sums to -1
                "negative_cycle_reachable",
                vec![vec![(1, 1)], vec![(2, 1)], vec![(1, -2)]],
                0,
                Err(NegativeCycle),
            ),
            (
                // 1→2→1 sums to -1, but nothing leads there from 0
                "negative_cycle_unreachable_from_src",
                vec![vec![], vec![(2, 1)], vec![(1, -2)]],
                0,
                Ok(vec![Some(0), None, None]),
            ),
        ];
        for (name, graph, src, want) in cases {
            assert_eq!(bellman_ford(&graph, src), want, "{name}");
        }
    }

    #[test]
    fn bellman_ford_matches_floyd_warshall() {
        let mut rng = Rng(6);
        let mut cycles = 0;
        for _ in 0..1000 {
            let n = rng.between(1, 7) as usize;
            let count = rng.below((n * (n - 1) + 1) as u64) as usize;
            let edges = random_edges(&mut rng, n, count, -3, 6, false);
            let src = rng.below(n as u64) as usize;
            let fw = floyd_warshall(n, &edges);
            let reachable_cycle =
                (0..n).any(|v| fw[src][v].is_some() && fw[v][v].is_some_and(|d| d < 0));
            let got = bellman_ford(&adjacency(n, &edges), src);
            if reachable_cycle {
                cycles += 1;
                assert_eq!(got, Err(NegativeCycle), "{edges:?} from {src}");
            } else {
                assert_eq!(got, Ok(fw[src].clone()), "{edges:?} from {src}");
            }
        }
        assert!(
            cycles > 50,
            "too few negative cycles to test detection: {cycles}"
        );
    }

    #[test]
    fn bellman_ford_large_input() {
        // Reweighting by potentials, w + h[u] - h[v], makes many edges
        // negative but keeps every cycle's sum, so there is no negative cycle.
        let mut rng = Rng(7);
        let h: Vec<i32> = (0..100).map(|_| rng.between(0, 100)).collect();
        let mut edges = random_edges(&mut rng, 100, 6000, 0, 100, false);
        for e in &mut edges {
            e[2] += h[e[0] as usize] - h[e[1] as usize];
        }
        let fw = floyd_warshall(100, &edges);
        for src in [0, 50] {
            assert_eq!(
                bellman_ford(&adjacency(100, &edges), src),
                Ok(fw[src].clone())
            );
        }
    }
}
