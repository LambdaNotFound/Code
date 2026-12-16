//! Graph modeling: adjacency lists from an edge list and two-coloring
//! (bipartite check). Traversal orders live in ../bfs, ../dfs,
//! ../topological_sort and ../shortest_path.
//!
//! In Rust, model a graph as indices, `Vec<Vec<usize>>`, not as `Rc<RefCell>`
//! nodes pointing at each other: indices have no ownership cycles, and
//! cloning the graph is `.clone()`. LeetCode offers no Rust template for 133
//! (Clone Graph). Lines marked SLOT change from problem to problem.

use std::collections::VecDeque;

/// Adjacency lists over nodes `0..n`. 261, 323, 547, 1971.
pub fn build_adjacency(n: usize, edges: &[[usize; 2]], directed: bool) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &[u, v] in edges {
        adj[u].push(v);
        if !directed {
            adj[v].push(u);
        }
    }
    adj
}

/// Two-color by BFS; a same-colored neighbor is an odd cycle. 785, 886.
pub fn is_bipartite(adj: &[Vec<usize>]) -> bool {
    let mut color: Vec<Option<bool>> = vec![None; adj.len()];
    for start in 0..adj.len() {
        if color[start].is_some() {
            continue;
        }
        color[start] = Some(false);
        let mut queue = VecDeque::from([start]);
        while let Some(u) = queue.pop_front() {
            let side = color[u];
            for &v in &adj[u] {
                match color[v] {
                    None => {
                        color[v] = side.map(|s| !s);
                        queue.push_back(v);
                    }
                    c if c == side => return false, // SLOT: the conflict rule
                    _ => {}
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacency() {
        let edges = [[0, 1], [1, 2]];
        assert_eq!(
            build_adjacency(3, &edges, false),
            vec![vec![1], vec![0, 2], vec![1]]
        );
        assert_eq!(
            build_adjacency(3, &edges, true),
            vec![vec![1], vec![2], vec![]]
        );
    }

    #[test]
    fn bipartite() {
        assert!(is_bipartite(&[
            vec![1, 3],
            vec![0, 2],
            vec![1, 3],
            vec![0, 2]
        ]));
        let triangle = build_adjacency(3, &[[0, 1], [1, 2], [2, 0]], false);
        assert!(!is_bipartite(&triangle));
    }

    #[test]
    fn index_graph_clones_by_value() {
        let adj = build_adjacency(4, &[[0, 1], [1, 2], [2, 3], [3, 0]], false);
        let copy = adj.clone(); // 133 in Rust terms
        assert_eq!(copy, adj);
    }
}
