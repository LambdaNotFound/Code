//! Topological order of a directed graph, or a report of a cycle.
//!
//! Kahn's algorithm peels nodes with no incoming edges; the DFS version
//! emits nodes in reverse post-order. Edges are `[u, v]` meaning u comes
//! before v; LeetCode's course pairs `[a, b]` mean b before a, so flip
//! them. Lines marked SLOT change from problem to problem.

use std::collections::VecDeque;

fn adjacency(n: usize, edges: &[[usize; 2]]) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &[u, v] in edges {
        adj[u].push(v);
    }
    adj
}

/// Kahn's algorithm; `None` on a cycle (fewer than n nodes come out). 207, 210, 1136.
pub fn topo_sort(n: usize, edges: &[[usize; 2]]) -> Option<Vec<usize>> {
    let adj = adjacency(n, edges);
    let mut indeg = vec![0; n];
    for &[_, v] in edges {
        indeg[v] += 1;
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|&v| indeg[v] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            // SLOT: per-node work, e.g. a DP over the order
            indeg[v] -= 1;
            if indeg[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    (order.len() == n).then_some(order)
}

#[derive(Clone, Copy, PartialEq)]
enum Color {
    White, // unvisited
    Gray,  // on the current DFS path
    Black, // finished
}

/// Three-colour DFS; reaching a Gray node is a back edge, so a cycle. 207, 210, 802.
pub fn topo_sort_dfs(n: usize, edges: &[[usize; 2]]) -> Option<Vec<usize>> {
    fn visit(u: usize, adj: &[Vec<usize>], color: &mut [Color], order: &mut Vec<usize>) -> bool {
        color[u] = Color::Gray;
        for &v in &adj[u] {
            let ok = match color[v] {
                Color::Gray => false,
                Color::White => visit(v, adj, color, order),
                Color::Black => true,
            };
            if !ok {
                return false;
            }
        }
        color[u] = Color::Black;
        order.push(u); // post-order: after everything u points to
        true
    }
    let adj = adjacency(n, edges);
    let mut color = vec![Color::White; n];
    let mut order = Vec::with_capacity(n);
    for u in 0..n {
        if color[u] == Color::White && !visit(u, &adj, &mut color, &mut order) {
            return None;
        }
    }
    order.reverse();
    Some(order)
}

/// Tree centre by trimming leaves layer by layer. 310.
pub fn find_min_height_trees(n: usize, edges: &[[usize; 2]]) -> Vec<usize> {
    if n == 1 {
        return vec![0];
    }
    let mut adj = vec![Vec::new(); n];
    for &[u, v] in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut degree: Vec<usize> = adj.iter().map(Vec::len).collect();
    let mut leaves: Vec<usize> = (0..n).filter(|&v| degree[v] == 1).collect();
    let mut remaining = n;
    while remaining > 2 {
        remaining -= leaves.len();
        let mut next = Vec::new();
        for &leaf in &leaves {
            for &v in &adj[leaf] {
                if degree[v] == 0 {
                    continue; // already trimmed; usize can't go below 0
                }
                degree[v] -= 1;
                if degree[v] == 1 {
                    next.push(v);
                }
            }
        }
        leaves = next;
    }
    leaves
}

/// Alphabet order from a sorted word list, or "" if none exists. 269, 953.
pub fn alien_order(words: &[&str]) -> String {
    let mut present = [false; 26];
    let mut adj: [Vec<usize>; 26] = Default::default();
    let mut indeg = [0; 26];
    for w in words {
        for c in w.bytes() {
            present[(c - b'a') as usize] = true;
        }
    }
    for pair in words.windows(2) {
        // SLOT: how the edges are derived
        let (a, b) = (pair[0].as_bytes(), pair[1].as_bytes());
        match a.iter().zip(b).find(|(x, y)| x != y) {
            Some((&x, &y)) => {
                adj[(x - b'a') as usize].push((y - b'a') as usize);
                indeg[(y - b'a') as usize] += 1;
            }
            None if a.len() > b.len() => return String::new(), // "abc" before "ab"
            None => {}
        }
    }
    let mut queue: VecDeque<usize> = (0..26).filter(|&c| present[c] && indeg[c] == 0).collect();
    let mut order = String::new();
    while let Some(c) = queue.pop_front() {
        order.push((b'a' + c as u8) as char);
        for &v in &adj[c] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    let letters = present.iter().filter(|&&p| p).count();
    if order.len() == letters {
        order
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COURSES: [[usize; 2]; 4] = [[0, 1], [0, 2], [1, 3], [2, 3]];

    #[test]
    fn kahn() {
        assert_eq!(topo_sort(4, &COURSES), Some(vec![0, 1, 2, 3]));
        assert_eq!(topo_sort(2, &[[0, 1], [1, 0]]), None);
    }

    #[test]
    fn dfs() {
        assert_eq!(topo_sort_dfs(4, &COURSES), Some(vec![0, 2, 1, 3]));
        assert_eq!(topo_sort_dfs(3, &[[0, 1], [1, 2], [2, 1]]), None);
    }

    #[test]
    fn tree_centre() {
        assert_eq!(find_min_height_trees(4, &[[1, 0], [1, 2], [1, 3]]), [1]);
        let edges = [[3, 0], [3, 1], [3, 2], [3, 4], [5, 4]];
        assert_eq!(find_min_height_trees(6, &edges), [3, 4]);
        assert_eq!(find_min_height_trees(1, &[]), [0]);
    }

    #[test]
    fn alien() {
        assert_eq!(alien_order(&["wrt", "wrf", "er", "ett", "rftt"]), "wertf");
        assert_eq!(alien_order(&["z", "x"]), "zx");
        assert_eq!(alien_order(&["z", "x", "z"]), "");
        assert_eq!(alien_order(&["abc", "ab"]), "");
    }
}
