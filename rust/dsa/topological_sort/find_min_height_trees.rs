//! LeetCode 310. Minimum Height Trees, by trimming leaves and by two BFS
//! passes

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 310. Minimum Height Trees | NOT classic topo sort, Tree center = optimal root
     *
     * Given a tree of n nodes labelled from 0 to n - 1,
     * Return a list of all MHTs' root labels.
     *
     * The height of a rooted tree is the number of edges on the
     * longest downward path between the root and a leaf.
     *
     * The best roots are the tree's centre: the middle one or two nodes of a
     * longest path. Trim every leaf at once, layer by layer, the way Kahn's
     * algorithm removes zero-indegree nodes; each layer takes a node off both
     * ends of every longest path. When the nodes left are all leaves of the
     * current layer (one or two of them), they are the centre.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/topological_sort/find_min_height_trees.go
     */
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        if n == 1 {
            return vec![0];
        }

        let n = n as usize;
        let mut degree = vec![0; n];
        let mut adj_list: Vec<Vec<usize>> = vec![Vec::new(); n];
        for edge in &edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            degree[a] += 1;
            degree[b] += 1;
            adj_list[a].push(b);
            adj_list[b].push(a);
        }

        let mut queue: VecDeque<usize> = (0..n).filter(|&i| degree[i] == 1).collect();
        let mut nodes_left = n;
        while queue.len() < nodes_left {
            let size = queue.len();
            nodes_left -= size;
            for _ in 0..size {
                let node = queue.pop_front().unwrap();
                for &neighbor in &adj_list[node] {
                    degree[neighbor] -= 1;
                    if degree[neighbor] == 1 {
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        queue.into_iter().map(|i| i as i32).collect()
    }

    // find_min_height_trees_two_pass_bfs finds the centre directly. A BFS from
    // any node ends at one end of a longest path (a diameter), a BFS from that
    // end reaches the other, and the parent links trace the path between
    // them. Its middle one or two nodes are the answer.
    //
    // Time: O(n), two BFS passes
    // Space: O(n)
    pub fn find_min_height_trees_two_pass_bfs(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        const NONE: usize = usize::MAX;

        // BFS from a given start, returns (farthest node, parent links)
        fn bfs(start: usize, graph: &[Vec<usize>]) -> (usize, Vec<usize>) {
            let mut dist = vec![NONE; graph.len()];
            let mut parent = vec![NONE; graph.len()];
            dist[start] = 0;
            let mut queue = VecDeque::from([start]);
            let mut farthest = start;
            while let Some(node) = queue.pop_front() {
                if dist[node] > dist[farthest] {
                    farthest = node;
                }
                for &neighbor in &graph[node] {
                    if dist[neighbor] == NONE {
                        dist[neighbor] = dist[node] + 1;
                        parent[neighbor] = node;
                        queue.push_back(neighbor);
                    }
                }
            }
            (farthest, parent)
        }

        if n == 1 {
            return vec![0];
        }

        // build adjacency list
        let mut graph: Vec<Vec<usize>> = vec![Vec::new(); n as usize];
        for edge in &edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            graph[a].push(b);
            graph[b].push(a);
        }

        // pass 1: find one endpoint of the diameter
        let (endpoint1, _) = bfs(0, &graph);

        // pass 2: find other endpoint + track path
        let (endpoint2, parent) = bfs(endpoint1, &graph);

        // reconstruct diameter path from endpoint2 back to endpoint1
        let mut path = Vec::new();
        let mut node = endpoint2;
        while node != NONE {
            path.push(node as i32);
            node = parent[node];
        }

        // centers are middle node(s) of diameter path
        let mid = path.len() / 2;
        if path.len() % 2 == 1 {
            vec![path[mid]]
        } else {
            vec![path[mid - 1], path[mid]]
        }
    }
}

/**
 * Tests: the Go cases for both versions, a brute force that roots the tree
 * at every node, and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::topological_sort::topological_sort::tests::Rng;
    use std::collections::VecDeque;

    type Solve = fn(i32, Vec<Vec<i32>>) -> Vec<i32>;
    const METHODS: [(&str, Solve); 2] = [
        ("find_min_height_trees", Solution::find_min_height_trees),
        (
            "find_min_height_trees_two_pass_bfs",
            Solution::find_min_height_trees_two_pass_bfs,
        ),
    ];

    fn sorted(mut v: Vec<i32>) -> Vec<i32> {
        v.sort_unstable();
        v
    }

    /// Roots the tree at every node in turn, measures its height by BFS,
    /// and returns the roots of least height.
    fn min_height_roots_brute(n: usize, edges: &[Vec<i32>]) -> Vec<i32> {
        let mut graph = vec![Vec::new(); n];
        for e in edges {
            graph[e[0] as usize].push(e[1] as usize);
            graph[e[1] as usize].push(e[0] as usize);
        }
        let heights: Vec<usize> = (0..n)
            .map(|root| {
                let mut dist = vec![usize::MAX; n];
                dist[root] = 0;
                let mut queue = VecDeque::from([root]);
                let mut height = 0;
                while let Some(node) = queue.pop_front() {
                    height = height.max(dist[node]);
                    for &next in &graph[node] {
                        if dist[next] == usize::MAX {
                            dist[next] = dist[node] + 1;
                            queue.push_back(next);
                        }
                    }
                }
                height
            })
            .collect();
        let best = *heights.iter().min().unwrap();
        (0..n)
            .filter(|&r| heights[r] == best)
            .map(|r| r as i32)
            .collect()
    }

    /// Joins each node after the first to an earlier one, under a random
    /// labelling, with each edge's ends in random order.
    fn random_tree(rng: &mut Rng, n: usize) -> Vec<Vec<i32>> {
        let label = rng.perm(n);
        let mut edges: Vec<Vec<i32>> = (1..n)
            .map(|i| {
                let (a, b) = (label[i] as i32, label[rng.below(i as u64) as usize] as i32);
                if rng.below(2) == 0 {
                    vec![a, b]
                } else {
                    vec![b, a]
                }
            })
            .collect();
        rng.shuffle(&mut edges);
        edges
    }

    #[test]
    fn find_min_height_trees() {
        // same cases as Test_findMinHeightTrees in go/dsa/topological_sort/find_min_height_trees_test.go
        type Case<'a> = (i32, &'a [[i32; 2]], &'a [i32]);
        let cases: &[Case] = &[
            (1, &[], &[0]),
            (2, &[[0, 1]], &[0, 1]),
            (4, &[[1, 0], [1, 2], [1, 3]], &[1]),
            (6, &[[3, 0], [3, 1], [3, 2], [3, 4], [5, 4]], &[3, 4]),
            (5, &[[0, 1], [1, 2], [2, 3], [3, 4]], &[2]),
            (4, &[[0, 1], [1, 2], [2, 3]], &[1, 2]),
            // the long arm 0-1-2-3-4 decides the centre, not the busy node 5
            (
                9,
                &[
                    [0, 1],
                    [1, 2],
                    [2, 3],
                    [3, 4],
                    [4, 5],
                    [5, 6],
                    [5, 7],
                    [5, 8],
                ],
                &[3],
            ),
        ];
        for (name, solve) in METHODS {
            for &(n, edges, want) in cases {
                let edges: Vec<Vec<i32>> = edges.iter().map(|e| e.to_vec()).collect();
                assert_eq!(sorted(solve(n, edges)), want, "{name} n={n}");
            }
        }
    }

    #[test]
    fn find_min_height_trees_matches_brute() {
        let mut rng = Rng(0x94D0_49BB_1331_11EB);
        for _ in 0..2000 {
            let n = rng.between(1, 30) as usize;
            let edges = random_tree(&mut rng, n);
            let want = min_height_roots_brute(n, &edges);
            for (name, solve) in METHODS {
                assert_eq!(
                    sorted(solve(n as i32, edges.clone())),
                    want,
                    "{name} {n} {edges:?}"
                );
            }
        }
    }

    #[test]
    fn find_min_height_trees_large_inputs() {
        let mut rng = Rng(0x2127_599B_F432_5C37);
        let n = 20000; // LeetCode's limit

        // a path of 20,000 nodes in random order: its two middle nodes
        let path = rng.perm(n);
        let path_edges: Vec<Vec<i32>> = (1..n)
            .map(|i| vec![path[i - 1] as i32, path[i] as i32])
            .collect();
        let path_centre = sorted(vec![path[n / 2 - 1] as i32, path[n / 2] as i32]);
        // a star: the hub
        let star_edges: Vec<Vec<i32>> = (1..n as i32).map(|i| vec![i, 0]).collect();
        // a random tree, checked against the brute force at 2000 nodes and
        // the two versions against each other at 20,000
        let small = random_tree(&mut rng, 2000);
        let small_want = min_height_roots_brute(2000, &small);
        let big = random_tree(&mut rng, n);

        for (name, solve) in METHODS {
            assert_eq!(
                sorted(solve(n as i32, path_edges.clone())),
                path_centre,
                "{name}"
            );
            assert_eq!(solve(n as i32, star_edges.clone()), vec![0], "{name}");
            assert_eq!(sorted(solve(2000, small.clone())), small_want, "{name}");
        }
        assert_eq!(
            sorted(Solution::find_min_height_trees(n as i32, big.clone())),
            sorted(Solution::find_min_height_trees_two_pass_bfs(n as i32, big))
        );
    }
}
