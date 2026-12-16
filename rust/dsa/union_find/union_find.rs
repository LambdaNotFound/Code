//! LeetCode union find problems: number of connected components in an
//! undirected graph, longest consecutive sequence; and four union find
//! templates, which solve no LeetCode problem
//!
//! translated from go/dsa/union_find/union_find.go

use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

/**
 * Union Find Template (string nodes)
 *
 * find creates a node the first time it meets it, then follows parents to
 * the root, pointing each node on the way straight at the root (path
 * compression). union links one root under the other and reports whether
 * the two were apart. Returns the number of components among the nodes
 * the edges name.
 *
 * To finalize the map, call find on every node after all unions, as the
 * count at the end does.
 *
 * find walks up in a loop where Go recurses: with no rank or size, a run
 * of unions can build a tree as deep as there are nodes, one stack frame
 * per level, and a test thread has 2 MiB of stack.
 *
 * translated from go/dsa/union_find/union_find.go (unionFindString)
 */
pub fn union_find_string(graph: &[[&str; 2]]) -> usize {
    fn find<'a>(parent: &mut HashMap<&'a str, &'a str>, x: &'a str) -> &'a str {
        let mut root = *parent.entry(x).or_insert(x);
        while parent[root] != root {
            root = parent[root];
        }
        let mut x = x;
        while parent[x] != root {
            // second pass: point the path at the root
            let next = parent[x];
            parent.insert(x, root);
            x = next;
        }
        root
    }

    fn union<'a>(parent: &mut HashMap<&'a str, &'a str>, x: &'a str, y: &'a str) -> bool {
        let (root_x, root_y) = (find(parent, x), find(parent, y));
        if root_x == root_y {
            return false;
        }
        parent.insert(root_x, root_y);
        true
    }

    let mut parent = HashMap::new();
    for &[x, y] in graph {
        union(&mut parent, x, y);
    }

    let nodes: Vec<&str> = parent.keys().copied().collect();
    let roots: HashSet<&str> = nodes.into_iter().map(|x| find(&mut parent, x)).collect();
    roots.len()
}

/**
 * Union Find Template
 *
 * Nodes 0..n-1, each its own parent at first, with path compression in
 * find. Returns the number of components: n, less one for every union
 * that joins two.
 *
 * find loops for the same reason as in union_find_string.
 *
 * translated from go/dsa/union_find/union_find.go (unionFind)
 */
pub fn union_find(n: usize, graph: &[[usize; 2]]) -> usize {
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        let mut root = x;
        while parent[root] != root {
            root = parent[root];
        }
        while parent[x] != root {
            // second pass: point the path at the root
            let next = parent[x];
            parent[x] = root;
            x = next;
        }
        root
    }

    fn union(parent: &mut [usize], x: usize, y: usize) -> bool {
        let (root_x, root_y) = (find(parent, x), find(parent, y));
        if root_x == root_y {
            return false;
        }
        parent[root_x] = root_y;
        true
    }

    let mut parent: Vec<usize> = (0..n).collect();
    let mut components = n;
    for &[x, y] in graph {
        if union(&mut parent, x, y) {
            components -= 1;
        }
    }
    components
}

/**
 * union hangs the root of lower rank (a bound on its tree's height) under
 * the other, so trees stay O(log n) tall even without path compression.
 * That is also why find can recurse here: no tree is deeper than log2(n).
 *
 * translated from go/dsa/union_find/union_find.go (unionFindByRank)
 */
pub fn union_find_by_rank(n: usize, graph: &[[usize; 2]]) -> usize {
    fn find(parent: &mut [usize], x: usize) -> usize {
        if parent[x] != x {
            let up = parent[x];
            parent[x] = find(parent, up);
        }
        parent[x]
    }

    fn union(parent: &mut [usize], rank: &mut [usize], x: usize, y: usize) -> bool {
        let (root_x, root_y) = (find(parent, x), find(parent, y));
        if root_x == root_y {
            return false;
        }
        match rank[root_x].cmp(&rank[root_y]) {
            Ordering::Less => parent[root_x] = root_y,
            Ordering::Greater => parent[root_y] = root_x,
            Ordering::Equal => {
                parent[root_y] = root_x;
                rank[root_x] += 1;
            }
        }
        true
    }

    let mut parent: Vec<usize> = (0..n).collect();
    let mut rank = vec![0; n];
    let mut components = n;
    for &[x, y] in graph {
        if union(&mut parent, &mut rank, x, y) {
            components -= 1;
        }
    }
    components
}

/**
 * union hangs the smaller tree under the larger, which gives the same
 * O(log n) height bound, so find recurses here too.
 *
 * translated from go/dsa/union_find/union_find.go (unionFindBySize)
 */
pub fn union_find_by_size(n: usize, graph: &[[usize; 2]]) -> usize {
    fn find(parent: &mut [usize], x: usize) -> usize {
        if parent[x] != x {
            let up = parent[x];
            parent[x] = find(parent, up);
        }
        parent[x]
    }

    fn union(parent: &mut [usize], size: &mut [usize], x: usize, y: usize) -> bool {
        let (root_x, root_y) = (find(parent, x), find(parent, y));
        if root_x == root_y {
            return false;
        }
        if size[root_x] < size[root_y] {
            parent[root_x] = root_y;
            size[root_y] += size[root_x];
        } else {
            parent[root_y] = root_x;
            size[root_x] += size[root_y];
        }
        true
    }

    let mut parent: Vec<usize> = (0..n).collect();
    let mut size = vec![1; n];
    let mut components = n;
    for &[x, y] in graph {
        if union(&mut parent, &mut size, x, y) {
            components -= 1;
        }
    }
    components
}

pub struct Solution;

impl Solution {
    /**
     * 323. Number of Connected Components in an Undirected Graph
     *
     * Return the number of connected components among nodes 0..n-1.
     *
     * Union find with path compression and union by size: start with n
     * components, and each edge that joins two of them removes one.
     *
     * Time:
     * initialize parent/size:   O(n)
     * process each edge:        O(e · α(n))   ← e unions, each costs α(n) amortized
     *
     * total:                    O(n + e · α(n)), in practice this is O(n + e).
     *
     * Amortized find cost, union by rank/size only: O(log n)
     *
     * Space: O(n)
     * translated from go/dsa/union_find/union_find.go
     */
    pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        fn find(parent: &mut [usize], x: usize) -> usize {
            if parent[x] != x {
                parent[x] = find(parent, parent[x]); // union by size keeps this O(log n) deep
            }
            parent[x]
        }

        let n = n as usize;
        let mut parent: Vec<usize> = (0..n).collect();
        let mut size = vec![1; n];
        let mut components = n as i32;
        for edge in &edges {
            let (mut root_x, mut root_y) = (
                find(&mut parent, edge[0] as usize),
                find(&mut parent, edge[1] as usize),
            );
            if root_x == root_y {
                continue;
            }
            if size[root_x] < size[root_y] {
                (root_x, root_y) = (root_y, root_x);
            }
            parent[root_y] = root_x;
            size[root_x] += size[root_y];
            components -= 1;
        }
        components
    }

    // count_components_bfs: a BFS from each node not yet visited marks one
    // whole component.
    // Time: O(n + e)
    // Space: O(n + e)
    pub fn count_components_bfs(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        let n = n as usize;
        let mut adj_list = vec![Vec::new(); n];
        for edge in &edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            adj_list[a].push(b);
            adj_list[b].push(a);
        }

        let mut visited = vec![false; n];
        let mut components = 0;
        for node in 0..n {
            if visited[node] {
                continue;
            }
            // BFS from unvisited node — explores entire component
            components += 1;
            visited[node] = true;
            let mut queue = VecDeque::from([node]);
            while let Some(cur) = queue.pop_front() {
                for &neighbor in &adj_list[cur] {
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        components
    }

    // count_components_dfs: the same with a recursive DFS, which goes as deep
    // as the longest path, up to n = 2000 calls (tested on a 2000-node path).
    // Time: O(n + e)
    // Space: O(n + e)
    pub fn count_components_dfs(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        fn dfs(node: usize, adj_list: &[Vec<usize>], visited: &mut [bool]) {
            visited[node] = true;
            for &neighbor in &adj_list[node] {
                if !visited[neighbor] {
                    dfs(neighbor, adj_list, visited);
                }
            }
        }

        let n = n as usize;
        let mut adj_list = vec![Vec::new(); n];
        for edge in &edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            adj_list[a].push(b);
            adj_list[b].push(a);
        }

        let mut visited = vec![false; n];
        let mut components = 0;
        for node in 0..n {
            if !visited[node] {
                components += 1;
                dfs(node, &adj_list, &mut visited);
            }
        }
        components
    }

    /**
     * 128. Longest Consecutive Sequence
     *
     * Return the length of the longest run of consecutive integers in nums,
     * in O(n) time.
     *
     * HashSet is strictly simpler for this problem — Union Find shines when the problem has dynamic updates
     * (adding numbers one by one and querying max sequence length after each insertion).
     * go/dsa/hash_table/set.go (and rust/dsa/hash_table/set.rs) has the hash-set version.
     *
     * Each number is a node; union it with num+1 when that is present, and
     * keep each component's size at its root. The answer is the largest size.
     *
     * Time: O(n · α(n))
     * Space: O(n)
     * translated from go/dsa/union_find/union_find.go
     */
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        #[derive(Default)]
        struct UnionFind {
            parent: HashMap<i32, i32>,
            rank: HashMap<i32, u32>,
            size: HashMap<i32, i32>, // size of each component
        }

        impl UnionFind {
            fn add(&mut self, x: i32) {
                if let Entry::Vacant(slot) = self.parent.entry(x) {
                    slot.insert(x);
                    self.rank.insert(x, 0);
                    self.size.insert(x, 1);
                }
            }

            fn find(&mut self, x: i32) -> i32 {
                let p = self.parent[&x];
                if p == x {
                    return x;
                }
                let root = self.find(p); // union by rank keeps this O(log n) deep
                self.parent.insert(x, root); // path compression
                root
            }

            fn union(&mut self, x: i32, y: i32) {
                let (mut px, mut py) = (self.find(x), self.find(y));
                if px == py {
                    return;
                }
                if self.rank[&px] < self.rank[&py] {
                    (px, py) = (py, px); // union by rank
                }
                self.parent.insert(py, px);
                let merged = self.size[&px] + self.size[&py];
                self.size.insert(px, merged);
                if self.rank[&px] == self.rank[&py] {
                    *self.rank.get_mut(&px).unwrap() += 1;
                }
            }

            fn max_size(&self) -> i32 {
                self.parent
                    .iter()
                    .filter(|(x, px)| x == px)
                    .map(|(x, _)| self.size[x])
                    .max()
                    .unwrap_or(0)
            }
        }

        let mut uf = UnionFind::default();
        let num_set: HashSet<i32> = nums.iter().copied().collect();
        for &num in &nums {
            uf.add(num);
        }
        for &num in &nums {
            if num_set.contains(&(num + 1)) {
                uf.union(num, num + 1); // union consecutive neighbors
            }
        }
        uf.max_size()
    }
}

/**
 * Tests: the Go cases, a BFS component count on random graphs, a sort for
 * 128, LeetCode's largest inputs, and 100,000-node chains for the
 * templates. `Rng`, `components_brute` and `random_graph` are shared with
 * the folder's other test modules.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::{Solution, union_find, union_find_by_rank, union_find_by_size, union_find_string};
    use std::collections::{HashSet, VecDeque};

    /// xorshift; the crate has no rand
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        pub(crate) fn between(&mut self, lo: i64, hi: i64) -> i64 {
            lo + self.below((hi - lo + 1) as u64) as i64
        }

        /// n letters drawn from alphabet
        pub(crate) fn letters(&mut self, n: usize, alphabet: &[u8]) -> String {
            (0..n)
                .map(|_| alphabet[self.below(alphabet.len() as u64) as usize] as char)
                .collect()
        }
    }

    /// Counts components with a BFS over an adjacency list.
    pub(crate) fn components_brute(n: usize, edges: &[Vec<i32>]) -> usize {
        let mut adj = vec![Vec::new(); n];
        for e in edges {
            adj[e[0] as usize].push(e[1] as usize);
            adj[e[1] as usize].push(e[0] as usize);
        }
        let (mut seen, mut count) = (vec![false; n], 0);
        for start in 0..n {
            if seen[start] {
                continue;
            }
            count += 1;
            seen[start] = true;
            let mut queue = VecDeque::from([start]);
            while let Some(node) = queue.pop_front() {
                for &next in &adj[node] {
                    if !seen[next] {
                        seen[next] = true;
                        queue.push_back(next);
                    }
                }
            }
        }
        count
    }

    /// Up to count distinct edges between distinct nodes.
    pub(crate) fn random_graph(rng: &mut Rng, n: usize, count: usize) -> Vec<Vec<i32>> {
        let mut seen = HashSet::new();
        let mut edges = Vec::new();
        for _ in 0..20 * count {
            if edges.len() == count {
                break;
            }
            let (a, b) = (rng.below(n as u64) as usize, rng.below(n as u64) as usize);
            if a == b || seen.contains(&(b, a)) || !seen.insert((a, b)) {
                continue;
            }
            edges.push(vec![a as i32, b as i32]);
        }
        edges
    }

    pub(crate) fn path(n: usize) -> Vec<Vec<i32>> {
        (1..n as i32).map(|i| vec![i - 1, i]).collect()
    }

    type Count = fn(i32, Vec<Vec<i32>>) -> i32;
    const METHODS: [(&str, Count); 3] = [
        ("count_components", Solution::count_components),
        ("count_components_bfs", Solution::count_components_bfs),
        ("count_components_dfs", Solution::count_components_dfs),
    ];

    #[test]
    fn count_components() {
        // same cases as Test_countComponents in go/dsa/union_find/union_find_test.go
        let cases: &[(i32, &[[i32; 2]], i32)] = &[
            (5, &[[0, 1], [1, 2], [3, 4]], 2),
            (5, &[[0, 1], [1, 2], [2, 3], [3, 4]], 1),
            (4, &[], 4),
            (3, &[[0, 1], [1, 2], [0, 2]], 1),
            (1, &[], 1),
            (2, &[[0, 1]], 1),
            (2, &[], 2),
            (5, &[[0, 1], [0, 2], [0, 3]], 2),
            (4, &[[0, 1], [1, 2], [3, 1]], 1),
        ];
        for (name, count) in METHODS {
            for &(n, edges, want) in cases {
                let edges: Vec<Vec<i32>> = edges.iter().map(|e| e.to_vec()).collect();
                assert_eq!(count(n, edges.clone()), want, "{name}({n}, {edges:?})");
            }
        }
    }

    #[test]
    fn longest_consecutive() {
        // same cases as Test_longestConsecutive in go/dsa/union_find/union_find_test.go
        let cases: &[(&[i32], i32)] = &[
            (&[100, 4, 200, 1, 3, 2], 4),
            (&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1], 9),
            (&[], 0),
            (&[5], 1),
            (&[2, 2, 2], 1),
            (&[1, 3, 5, 7], 1),
            (&[1, 2, 10, 11, 12], 3),
        ];
        for &(nums, want) in cases {
            assert_eq!(
                Solution::longest_consecutive(nums.to_vec()),
                want,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn components_matches_brute() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..3000 {
            let n = rng.between(1, 10) as usize;
            let count = rng.below(2 * n as u64) as usize;
            let edges = random_graph(&mut rng, n, count);
            let want = components_brute(n, &edges) as i32;
            for (name, count) in METHODS {
                assert_eq!(
                    count(n as i32, edges.clone()),
                    want,
                    "{name}({n}, {edges:?})"
                );
            }
        }
    }

    #[test]
    fn longest_consecutive_matches_brute() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        for _ in 0..3000 {
            let len = rng.below(12) as usize;
            let nums: Vec<i32> = (0..len).map(|_| rng.between(-10, 10) as i32).collect();
            let mut sorted = nums.clone();
            sorted.sort_unstable();
            sorted.dedup();
            let (mut best, mut run) = (0, 0);
            for i in 0..sorted.len() {
                run = if i > 0 && sorted[i] == sorted[i - 1] + 1 {
                    run + 1
                } else {
                    1
                };
                best = best.max(run);
            }
            assert_eq!(
                Solution::longest_consecutive(nums.clone()),
                best,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn union_find_large_inputs() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);

        // 323: n = 2000 with 5000 edges, and a 2000-node path (the DFS goes 2000 deep)
        let edges = random_graph(&mut rng, 2000, 5000);
        let want = components_brute(2000, &edges) as i32;
        for (name, count) in METHODS {
            assert_eq!(count(2000, edges.clone()), want, "{name}");
            assert_eq!(count(2000, path(2000)), 1, "{name}");
            assert_eq!(count(2000, Vec::new()), 2000, "{name}");
        }

        // 128: 10^5 numbers in [-10^9, 10^9] with a run of 50,000 planted
        let mut nums: Vec<i32> = (0..100000)
            .map(|_| rng.between(-1_000_000_000, 1_000_000_000) as i32)
            .collect();
        for i in 0..50000 {
            nums[2 * i] = 1_000_000_000 - i as i32;
        }
        assert!(Solution::longest_consecutive(nums) >= 50000);
        assert_eq!(
            Solution::longest_consecutive((1..=100000).rev().collect()),
            100000
        );
    }

    type Template = fn(usize, &[[usize; 2]]) -> usize;
    const TEMPLATES: [(&str, Template); 3] = [
        ("union_find", union_find),
        ("union_find_by_rank", union_find_by_rank),
        ("union_find_by_size", union_find_by_size),
    ];

    fn pairs(edges: &[Vec<i32>]) -> Vec<[usize; 2]> {
        edges
            .iter()
            .map(|e| [e[0] as usize, e[1] as usize])
            .collect()
    }

    #[test]
    fn union_find_templates() {
        // as in Go, the graphs reach every branch: a path, a triangle (union's
        // "already one root" return), equal ranks (by_rank's promotion), and
        // a lower-ranked or smaller root going under the other
        type Case = (usize, &'static [[usize; 2]], usize);
        let cases: &[Case] = &[
            (4, &[[0, 1], [1, 2], [2, 3]], 1),
            (3, &[[0, 1], [1, 2], [0, 2]], 1),
            (5, &[], 5),
            (4, &[[0, 1], [2, 3], [0, 2]], 1),
            (4, &[[0, 1], [1, 2], [2, 3], [0, 3]], 1),
            (3, &[[0, 1], [2, 0]], 1),
            (4, &[[0, 1], [0, 2], [3, 1]], 1),
            (5, &[[0, 1], [2, 3], [3, 4]], 2),
        ];
        for (name, template) in TEMPLATES {
            for &(n, graph, want) in cases {
                assert_eq!(template(n, graph), want, "{name}({n}, {graph:?})");
            }
        }
    }

    #[test]
    fn union_find_string_template() {
        let cases: &[(&[[&str; 2]], usize)] = &[
            (&[], 0),
            (&[["a", "b"]], 1),
            (&[["a", "b"], ["b", "c"], ["a", "c"]], 1),
            (&[["a", "b"], ["b", "c"], ["c", "d"]], 1),
            (&[["a", "b"], ["x", "y"], ["y", "z"]], 2),
        ];
        for &(graph, want) in cases {
            assert_eq!(union_find_string(graph), want, "{graph:?}");
        }
    }

    #[test]
    fn templates_match_brute() {
        let mut rng = Rng(0x94D0_49BB_1331_11EB);
        for _ in 0..2000 {
            let n = rng.between(1, 10) as usize;
            let count = rng.below(2 * n as u64) as usize;
            let edges = random_graph(&mut rng, n, count);
            let want = components_brute(n, &edges);
            for (name, template) in TEMPLATES {
                assert_eq!(template(n, &pairs(&edges)), want, "{name}({n}, {edges:?})");
            }
            // the string version counts only the nodes some edge names
            let named: HashSet<i32> = edges.iter().flatten().copied().collect();
            let labels: Vec<[String; 2]> = edges
                .iter()
                .map(|e| [e[0].to_string(), e[1].to_string()])
                .collect();
            let labelled: Vec<[&str; 2]> = labels
                .iter()
                .map(|[a, b]| [a.as_str(), b.as_str()])
                .collect();
            assert_eq!(
                union_find_string(&labelled),
                want - (n - named.len()),
                "{edges:?}"
            );
        }
    }

    #[test]
    fn templates_on_deep_chains() {
        // Joined in order, a path becomes one chain n deep under union_find
        // and union_find_string; the closing edge's find, and the string
        // version's final count, walk all of it, which a recursive find could
        // not do on a test thread's stack. The balanced versions recurse, so
        // a balancing bug that let either order build a deep tree would
        // overflow too.
        let n = 100_000;
        let path: Vec<[usize; 2]> = (0..n - 1).map(|i| [i, i + 1]).collect();
        let reversed: Vec<[usize; 2]> = (0..n - 1).map(|i| [i + 1, i]).collect();
        for (name, template) in TEMPLATES {
            for edges in [&path, &reversed] {
                let mut closed = edges.clone();
                closed.push([0, n - 1]);
                assert_eq!(template(n, &closed), 1, "{name}");
            }
            assert_eq!(template(n, &path[..n / 2]), n - n / 2, "{name}");
        }
        let labels: Vec<String> = (0..n).map(|i| i.to_string()).collect();
        let labelled: Vec<[&str; 2]> = path
            .iter()
            .map(|&[a, b]| [labels[a].as_str(), labels[b].as_str()])
            .collect();
        assert_eq!(union_find_string(&labelled), 1);
    }
}
