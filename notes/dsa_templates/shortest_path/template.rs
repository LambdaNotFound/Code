//! Weighted shortest paths: Dijkstra with lazy deletion, its minimax form on
//! a grid, Bellman-Ford limited to k edges, and 0-1 BFS.
//!
//! `BinaryHeap` is a max-heap, so entries are wrapped in `Reverse`. A better
//! distance pushes a new entry and the stale one is skipped when popped.
//! Distances are `Option<u64>`, `None` where unreachable. Lines marked SLOT
//! change from problem to problem.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Shortest distance from src; `adj[u] = [(v, w), ...]`. 743, 1514, 1976, 505.
pub fn dijkstra(adj: &[Vec<(usize, u64)>], src: usize) -> Vec<Option<u64>> {
    let mut dist: Vec<Option<u64>> = vec![None; adj.len()];
    dist[src] = Some(0);
    let mut heap = BinaryHeap::from([Reverse((0, src))]);
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u].is_some_and(|best| d > best) {
            continue; // stale entry
        }
        for &(v, w) in &adj[u] {
            let nd = d + w; // SLOT: how path costs combine
            if !matches!(dist[v], Some(best) if best <= nd) {
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

/// Least maximum height step from top-left to bottom-right. 1631, 778, 1102.
pub fn minimum_effort_path(heights: &[Vec<i32>]) -> i32 {
    let (rows, cols) = (heights.len(), heights[0].len());
    let mut effort = vec![vec![i32::MAX; cols]; rows];
    effort[0][0] = 0;
    let mut heap = BinaryHeap::from([Reverse((0, 0usize, 0usize))]);
    while let Some(Reverse((e, r, c))) = heap.pop() {
        if (r, c) == (rows - 1, cols - 1) {
            return e; // the first pop of a cell is final
        }
        if e > effort[r][c] {
            continue;
        }
        // wrapping_sub turns -1 into usize::MAX, which the bounds check rejects.
        for (nr, nc) in [
            (r, c + 1),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r.wrapping_sub(1), c),
        ] {
            if nr < rows && nc < cols {
                let ne = e.max((heights[nr][nc] - heights[r][c]).abs()); // SLOT: max, not sum
                if ne < effort[nr][nc] {
                    effort[nr][nc] = ne;
                    heap.push(Reverse((ne, nr, nc)));
                }
            }
        }
    }
    unreachable!("the target cell is always reachable")
}

/// Cheapest src -> dst with at most k stops: k+1 Bellman-Ford rounds. 787.
pub fn find_cheapest_price(
    n: usize,
    flights: &[[usize; 3]],
    src: usize,
    dst: usize,
    k: usize,
) -> Option<usize> {
    let mut dist: Vec<Option<usize>> = vec![None; n];
    dist[src] = Some(0);
    for _ in 0..=k {
        // SLOT: number of rounds = max edges
        let prev = dist.clone(); // relax from the last round only
        for &[u, v, w] in flights {
            let Some(du) = prev[u] else {
                continue; // u not reached in the previous round
            };
            if !matches!(dist[v], Some(dv) if dv <= du + w) {
                dist[v] = Some(du + w);
            }
        }
    }
    dist[dst]
}

/// Shortest distances with weights in {0, 1}; deque instead of heap. 1368, 2290.
pub fn zero_one_bfs(adj: &[Vec<(usize, u8)>], src: usize) -> Vec<Option<usize>> {
    let mut dist: Vec<Option<usize>> = vec![None; adj.len()];
    dist[src] = Some(0);
    let mut dq = VecDeque::from([src]);
    while let Some(u) = dq.pop_front() {
        let du = dist[u].expect("queued nodes have a distance");
        for &(v, w) in &adj[u] {
            let nd = du + usize::from(w);
            if !matches!(dist[v], Some(dv) if dv <= nd) {
                dist[v] = Some(nd);
                if w == 0 {
                    dq.push_front(v);
                } else {
                    dq.push_back(v);
                }
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dijkstra_small_graph() {
        let adj = vec![
            vec![(1, 4), (2, 1)],
            vec![(3, 1)],
            vec![(1, 2), (3, 5)],
            vec![],
            vec![],
        ];
        assert_eq!(
            dijkstra(&adj, 0),
            [Some(0), Some(3), Some(1), Some(4), None]
        );
    }

    #[test]
    fn minimax_grid() {
        assert_eq!(
            minimum_effort_path(&[vec![1, 2, 2], vec![3, 8, 2], vec![5, 3, 5]]),
            2
        );
        assert_eq!(
            minimum_effort_path(&[vec![1, 2, 3], vec![3, 8, 4], vec![5, 3, 5]]),
            1
        );
        assert_eq!(minimum_effort_path(&[vec![7]]), 0);
    }

    #[test]
    fn bellman_ford_k() {
        let flights = [
            [0, 1, 100],
            [1, 2, 100],
            [2, 0, 100],
            [1, 3, 600],
            [2, 3, 200],
        ];
        assert_eq!(find_cheapest_price(4, &flights, 0, 3, 1), Some(700));
        let tri = [[0, 1, 100], [1, 2, 100], [0, 2, 500]];
        assert_eq!(find_cheapest_price(3, &tri, 0, 2, 1), Some(200));
        assert_eq!(find_cheapest_price(3, &tri, 0, 2, 0), Some(500));
        assert_eq!(find_cheapest_price(3, &[[0, 1, 5]], 0, 2, 1), None);
    }

    #[test]
    fn zero_one() {
        let adj = vec![
            vec![(1, 1), (2, 0)],
            vec![(3, 1)],
            vec![(1, 0), (3, 1)],
            vec![],
        ];
        assert_eq!(zero_one_bfs(&adj, 0), [Some(0), Some(0), Some(0), Some(1)]);
    }
}
