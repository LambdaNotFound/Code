//! Graph traversals over adjacency lists
//!
//! 133 Clone Graph, the one LeetCode problem in go/dsa/graph, has no Rust
//! template on LeetCode, so it has no Rust solution here.

use std::collections::VecDeque;

/**
 * BFS
 *
 * Breadth-first traversal from start: every node reachable from it, nearest
 * first, each once. adj[v] lists the nodes v points to. Go walks *Node
 * pointers; a graph of shared, mutable nodes would need Rc<RefCell<...>> in
 * Rust, so nodes are indices into adj here, the usual Rust graph shape.
 *
 * Time: O(V + E)
 * Space: O(V) for the queue and the visited marks
 * translated from go/dsa/graph/graph.go (BFS)
 */
pub fn bfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; adj.len()];
    visited[start] = true; // marked when queued, so none is queued twice
    let mut order = Vec::new();
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        order.push(node);
        for &next in &adj[node] {
            if !visited[next] {
                visited[next] = true;
                queue.push_back(next);
            }
        }
    }
    order
}

/**
 * DFS
 *
 * Depth-first traversal from start, in preorder: a node, then everything
 * reachable through its first neighbor, then through its second, and so on,
 * each node once.
 *
 * Go recurses; a long path would overflow a test thread's 2 MiB stack, so
 * this keeps its own stack. A node is marked when it is popped, and its
 * neighbors are pushed in reverse, so the first neighbor is popped first:
 * the same order as the recursion.
 *
 * Time: O(V + E)
 * Space: O(V + E) for the stack, since a node can be pushed once per edge
 * into it
 * translated from go/dsa/graph/graph.go (DFS)
 */
pub fn dfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(node) = stack.pop() {
        if std::mem::replace(&mut visited[node], true) {
            continue; // reached again through another edge
        }
        order.push(node);
        stack.extend(adj[node].iter().rev());
    }
    order
}

/**
 * Tests: Go's graphs from go/dsa/graph/graph_test.go with nodes numbered from
 * 0, a check of dfs against plain recursion, and a path too long to recurse.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_and_dfs_orders() {
        // 0 → 1 → 3 → 0 and 0 → 2 → 3, with 4 unreachable (Go's nodes 1 to 5)
        let adj = vec![vec![1, 2], vec![3], vec![3], vec![0], vec![0]];
        assert_eq!(bfs(&adj, 0), [0, 1, 2, 3]);
        assert_eq!(dfs(&adj, 0), [0, 1, 3, 2]);

        let lone = vec![vec![]];
        assert_eq!(bfs(&lone, 0), [0]);
        assert_eq!(dfs(&lone, 0), [0]);

        // LeetCode's square, 0-1-2-3-0: BFS reaches 3 before 2, DFS goes round
        let square = vec![vec![1, 3], vec![0, 2], vec![1, 3], vec![0, 2]];
        assert_eq!(bfs(&square, 0), [0, 1, 3, 2]);
        assert_eq!(dfs(&square, 0), [0, 1, 2, 3]);
    }

    #[test]
    fn dfs_matches_recursion() {
        fn visit(adj: &[Vec<usize>], node: usize, visited: &mut [bool], order: &mut Vec<usize>) {
            if visited[node] {
                return;
            }
            visited[node] = true;
            order.push(node);
            for &next in &adj[node] {
                visit(adj, next, visited, order);
            }
        }

        let mut state: u64 = 133;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let n = 1 + next(8) as usize;
            let adj: Vec<Vec<usize>> = (0..n)
                .map(|_| (0..next(4)).map(|_| next(n as u64) as usize).collect())
                .collect();
            let start = next(n as u64) as usize;
            let mut order = Vec::new();
            visit(&adj, start, &mut vec![false; n], &mut order);
            assert_eq!(dfs(&adj, start), order, "{adj:?} from {start}");

            // BFS reaches the same nodes, nearest first
            let reached = bfs(&adj, start);
            let (mut a, mut b) = (reached.clone(), order.clone());
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b, "{adj:?} from {start}");
        }
    }

    #[test]
    fn dfs_long_path() {
        // 10⁵ nodes in a row: recursion would need 10⁵ nested calls
        let n = 100_000;
        let adj: Vec<Vec<usize>> = (0..n)
            .map(|i| if i + 1 < n { vec![i + 1] } else { vec![] })
            .collect();
        assert_eq!(dfs(&adj, 0), (0..n).collect::<Vec<_>>());
        assert_eq!(bfs(&adj, 0), (0..n).collect::<Vec<_>>());
    }
}
