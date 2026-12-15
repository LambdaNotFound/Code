//! LeetCode 261. Graph Valid Tree, by union find, DFS and BFS

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 261. Graph Valid Tree
     *
     * Given n nodes labelled 0..n-1 and a list of undirected edges, return
     * whether the edges make a valid tree.
     *
     *  1. a valid tree must have exactly n-1 edges
     *  2. no cycle in graph
     *  3. full connectivity
     *
     * With exactly n-1 edges, having no cycle is the same as being connected,
     * so after the count check, union the ends of every edge: an edge whose
     * ends already share a root closes a cycle. Union find with path
     * compression and union by rank.
     *
     * Time: O(n + e · α(n))
     * Space: O(n)
     * translated from go/dsa/union_find/graph_valid_tree.go
     */
    pub fn valid_tree(n: i32, edges: Vec<Vec<i32>>) -> bool {
        // find root of node with path compression
        fn find(parent: &mut [usize], node: usize) -> usize {
            if parent[node] != node {
                parent[node] = find(parent, parent[node]); // union by rank keeps this O(log n) deep
            }
            parent[node]
        }

        let n = n as usize;
        if edges.len() != n - 1 {
            return false;
        }

        let mut parent: Vec<usize> = (0..n).collect();
        let mut rank = vec![0; n];
        for edge in &edges {
            let (root_a, root_b) = (
                find(&mut parent, edge[0] as usize),
                find(&mut parent, edge[1] as usize),
            );
            if root_a == root_b {
                return false; // same root = cycle detected
            }
            // attach smaller rank tree under larger rank tree
            match rank[root_a].cmp(&rank[root_b]) {
                std::cmp::Ordering::Greater => parent[root_b] = root_a,
                std::cmp::Ordering::Less => parent[root_a] = root_b,
                std::cmp::Ordering::Equal => {
                    parent[root_b] = root_a;
                    rank[root_a] += 1;
                }
            }
        }
        true
    }

    // valid_tree_dfs: after the count check, a DFS from node 0 that skips the
    // edge back to its parent; reaching any other visited node is a cycle,
    // and a node left unvisited means the graph is disconnected. The
    // recursion goes as deep as the longest path, up to n = 2000 calls
    // (tested on a 2000-node path).
    // Time: O(n + e)
    // Space: O(n + e)
    pub fn valid_tree_dfs(n: i32, edges: Vec<Vec<i32>>) -> bool {
        fn dfs(node: usize, parent: usize, adj_list: &[Vec<usize>], visited: &mut [bool]) -> bool {
            visited[node] = true;
            for &neighbor in &adj_list[node] {
                if neighbor == parent {
                    continue; // skip parent edge — not a cycle in undirected graph
                }
                if visited[neighbor] || !dfs(neighbor, node, adj_list, visited) {
                    return false; // visited non-parent node = cycle detected
                }
            }
            true
        }

        let n = n as usize;
        if edges.len() != n - 1 {
            return false;
        }
        let mut adj_list = vec![Vec::new(); n];
        for edge in &edges {
            let (src, dst) = (edge[0] as usize, edge[1] as usize);
            adj_list[src].push(dst);
            adj_list[dst].push(src);
        }

        let mut visited = vec![false; n];
        // check no cycle from node 0, then full connectivity
        dfs(0, usize::MAX, &adj_list, &mut visited) && visited.iter().all(|&v| v)
    }

    // valid_tree_bfs: the same check with a BFS, recording each node's parent.
    // Time: O(n + e)
    // Space: O(n + e)
    pub fn valid_tree_bfs(n: i32, edges: Vec<Vec<i32>>) -> bool {
        // a valid tree must have exactly n-1 edges
        // more edges = cycle, fewer edges = disconnected
        let n = n as usize;
        if edges.len() != n - 1 {
            return false;
        }
        let mut adj_list = vec![Vec::new(); n];
        for edge in &edges {
            let (src, dst) = (edge[0] as usize, edge[1] as usize);
            adj_list[src].push(dst);
            adj_list[dst].push(src);
        }

        let mut visited = vec![false; n];
        let mut parent = vec![usize::MAX; n]; // no parent initially
        visited[0] = true;
        let mut queue = VecDeque::from([0]);
        while let Some(cur) = queue.pop_front() {
            for &neighbor in &adj_list[cur] {
                if neighbor == parent[cur] {
                    continue; // skip parent edge — not a cycle in undirected graph
                }
                if visited[neighbor] {
                    return false; // visited non-parent node = cycle detected
                }
                visited[neighbor] = true;
                parent[neighbor] = cur;
                queue.push_back(neighbor);
            }
        }

        // check all nodes were visited — ensures full connectivity
        visited.iter().all(|&v| v)
    }
}

/**
 * Tests: the Go cases for all three versions, a brute force on random
 * graphs near n-1 edges, and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::union_find::union_find::tests::{Rng, components_brute, path, random_graph};

    type Check = fn(i32, Vec<Vec<i32>>) -> bool;
    const METHODS: [(&str, Check); 3] = [
        ("valid_tree", Solution::valid_tree),
        ("valid_tree_dfs", Solution::valid_tree_dfs),
        ("valid_tree_bfs", Solution::valid_tree_bfs),
    ];

    /// A tree has n-1 edges and one component.
    fn valid_tree_brute(n: usize, edges: &[Vec<i32>]) -> bool {
        edges.len() + 1 == n && components_brute(n, edges) == 1
    }

    #[test]
    fn valid_tree() {
        // same cases as Test_validTree in go/dsa/union_find/graph_valid_tree_test.go
        let cases: &[(i32, &[[i32; 2]], bool)] = &[
            (5, &[[0, 1], [0, 2], [0, 3], [1, 4]], true),
            (5, &[[0, 1], [1, 2], [2, 3], [1, 3], [1, 4]], false),
            (1, &[], true),
            (2, &[[0, 1]], true),
            (2, &[], false),
            (3, &[[0, 1], [1, 2], [2, 0]], false),
            (4, &[[0, 1], [2, 3]], false),
            (4, &[[0, 1], [1, 2], [2, 3]], true),
            (5, &[[0, 1], [0, 2], [0, 3], [0, 4]], true),
            (3, &[[1, 0], [2, 0]], true),
            (4, &[[0, 1], [1, 2], [2, 0]], false), // n-1 edges, but a cycle and an isolated node
        ];
        for (name, check) in METHODS {
            for &(n, edges, want) in cases {
                let edges: Vec<Vec<i32>> = edges.iter().map(|e| e.to_vec()).collect();
                assert_eq!(check(n, edges.clone()), want, "{name}({n}, {edges:?})");
            }
        }
    }

    #[test]
    fn valid_tree_matches_brute() {
        let mut rng = Rng(0x94D0_49BB_1331_11EB);
        let (mut trees, mut others) = (0, 0);
        for _ in 0..3000 {
            let n = rng.between(1, 8) as usize;
            let count = (n as i64 - 2 + rng.below(3) as i64).max(0) as usize; // around n-1
            let edges = random_graph(&mut rng, n, count);
            let want = valid_tree_brute(n, &edges);
            if want {
                trees += 1;
            } else {
                others += 1;
            }
            for (name, check) in METHODS {
                assert_eq!(
                    check(n as i32, edges.clone()),
                    want,
                    "{name}({n}, {edges:?})"
                );
            }
        }
        assert!(trees > 300 && others > 300, "{trees} {others}");
    }

    #[test]
    fn valid_tree_large_inputs() {
        // LeetCode's limits: n = 2000, up to 5000 edges. A 2000-node path takes
        // the DFS 2000 deep. The ring through nodes 1..1999 also has n-1 edges,
        // but it closes a cycle and leaves node 0 alone.
        let mut rng = Rng(0x2127_599B_F432_5C37);
        let line = path(2000);
        let mut ring = line[1..].to_vec();
        ring.push(vec![1999, 1]);
        let edges = random_graph(&mut rng, 2000, 5000);
        for (name, check) in METHODS {
            assert!(check(2000, line.clone()), "{name}");
            assert!(!check(2000, ring.clone()), "{name}");
            assert!(!check(2000, edges.clone()), "{name}");
        }
    }
}
