//! Traveling Salesman by bitmask DP; not a LeetCode problem
//!
//! `dp[mask][i]` is the shortest path from city 0 that visits exactly the
//! cities in `mask` and ends at city `i`, or `None` if there is none. Go
//! builds this table in each function, with `math.MaxInt64` for "none";
//! here both share `shortest_paths`.
//!
//! Time: O(2ⁿ·n²) Space: O(2ⁿ·n)
//! translated from go/dsa/bitmask/tsp.go

fn shortest_paths(dist: &[Vec<i32>]) -> Vec<Vec<Option<i32>>> {
    let n = dist.len();
    let full = 1 << n;
    let mut dp = vec![vec![None; n]; full];
    dp[1][0] = Some(0); // only city 0 visited, standing at it
    for mask in 1..full {
        for i in 0..n {
            let Some(so_far) = dp[mask][i] else { continue };
            if mask & (1 << i) == 0 {
                continue;
            }
            for j in (0..n).filter(|j| mask & (1 << j) == 0) {
                let cost = so_far + dist[i][j];
                let best = &mut dp[mask | (1 << j)][j];
                if best.is_none_or(|best| cost < best) {
                    *best = Some(cost);
                }
            }
        }
    }
    dp
}

/// The open variant, a Hamiltonian path: start at city 0, visit every other
/// city exactly once, and stop at the last one. The best ending city wins.
///
/// translated from go/dsa/bitmask/tsp.go (tspOpen)
pub fn tsp_open(dist: &[Vec<i32>]) -> i32 {
    let dp = shortest_paths(dist);
    dp[dp.len() - 1]
        .iter()
        .flatten()
        .copied()
        .min()
        .expect("at least one city")
}

/// The closed variant, a Hamiltonian cycle and the classical TSP: the same
/// path, plus the leg from its last city back to city 0.
///
/// translated from go/dsa/bitmask/tsp.go (tspClosed)
pub fn tsp_closed(dist: &[Vec<i32>]) -> i32 {
    let dp = shortest_paths(dist);
    dp[dp.len() - 1]
        .iter()
        .enumerate()
        .filter_map(|(i, cost)| Some((*cost)? + dist[i][0]))
        .min()
        .expect("at least one city")
}

#[cfg(test)]
mod tests {
    // the tests share the functions' names, so they call them as super::

    fn four() -> Vec<Vec<i32>> {
        vec![
            vec![0, 10, 15, 20],
            vec![10, 0, 35, 25],
            vec![15, 35, 0, 30],
            vec![20, 25, 30, 0],
        ]
    }

    fn asymmetric() -> Vec<Vec<i32>> {
        vec![vec![0, 1, 100], vec![100, 0, 1], vec![1, 100, 0]]
    }

    fn three() -> Vec<Vec<i32>> {
        vec![vec![0, 1, 4], vec![1, 0, 2], vec![4, 2, 0]]
    }

    #[test]
    fn tsp_open() {
        let cases = [
            // same cases as Test_tspOpen in go/dsa/bitmask/tsp_test.go
            (vec![vec![0]], 0),
            (vec![vec![0, 3], vec![3, 0]], 3),
            (three(), 3),      // 0 → 1 → 2
            (four(), 65),      // 0 → 1 → 3 → 2; from city 2 it could be 50
            (asymmetric(), 2), // 0 → 1 → 2
        ];
        for (dist, want) in cases {
            assert_eq!(super::tsp_open(&dist), want, "{dist:?}");
        }
    }

    #[test]
    fn tsp_closed() {
        let cases = [
            // same cases as Test_tspClosed in go/dsa/bitmask/tsp_test.go
            (vec![vec![0]], 0),
            (vec![vec![0, 3], vec![3, 0]], 6),
            (three(), 7),
            (four(), 80),      // 0 → 1 → 3 → 2 → 0
            (asymmetric(), 3), // 0 → 1 → 2 → 0
        ];
        for (dist, want) in cases {
            assert_eq!(super::tsp_closed(&dist), want, "{dist:?}");
        }
    }

    #[test]
    fn tsp_closed_same_from_any_start() {
        // a cycle has no start: relabeling the cities so another one is
        // city 0 gives the same answer
        let four = four();
        for start in 0..4 {
            let order: Vec<usize> = (0..4).map(|k| (start + k) % 4).collect();
            let relabeled: Vec<Vec<i32>> = order
                .iter()
                .map(|&a| order.iter().map(|&b| four[a][b]).collect())
                .collect();
            assert_eq!(super::tsp_closed(&relabeled), 80, "start={start}");
        }
    }
}
