//! LeetCode 839. Similar String Groups, by BFS and by union find

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 839. Similar String Groups
     *
     * Two strings are similar if they are equal or one swap of two letters
     * turns one into the other, and similarity chains into groups. Return the
     * number of groups. Every string in strs is an anagram of every other, so
     * exactly two differing positions always mean one swap.
     *
     * 1. BFS
     *    a). optimized isSimilar(a, b string)
     *    b). index based visited array, e.g. strs = ["abc","abc"]
     *
     * 2. union-find
     *
     * A BFS from each string not yet grouped compares it with every other
     * string; each BFS is one group.
     *
     * Time: O(n² · L), n strings of length L
     * Space: O(n)
     * translated from go/dsa/union_find/similar_string_groups.go
     */
    pub fn num_similar_groups(strs: Vec<String>) -> i32 {
        fn is_similar(a: &[u8], b: &[u8]) -> bool {
            let mut diffs = 0;
            for (x, y) in a.iter().zip(b) {
                if x != y {
                    diffs += 1;
                    if diffs > 2 {
                        return false; // early exit
                    }
                }
            }
            diffs == 0 || diffs == 2 // identical or exactly one swap apart
        }

        let n = strs.len();
        let mut visited = vec![false; n];
        let mut groups = 0;
        for i in 0..n {
            if visited[i] {
                continue;
            }
            groups += 1;
            visited[i] = true;
            let mut queue = VecDeque::from([i]);
            while let Some(cur) = queue.pop_front() {
                for j in 0..n {
                    if !visited[j] && is_similar(strs[cur].as_bytes(), strs[j].as_bytes()) {
                        visited[j] = true;
                        queue.push_back(j);
                    }
                }
            }
        }
        groups
    }

    // num_similar_groups_uf: union every similar pair; groups start at n and
    // drop by one for each union that joins two.
    // Time: O(n² · L)
    // Space: O(n)
    pub fn num_similar_groups_uf(strs: Vec<String>) -> i32 {
        fn is_similar(a: &[u8], b: &[u8]) -> bool {
            let mut diffs = 0;
            for (x, y) in a.iter().zip(b) {
                if x != y {
                    diffs += 1;
                    if diffs > 2 {
                        return false;
                    }
                }
            }
            diffs == 0 || diffs == 2
        }

        fn find(parent: &mut [usize], x: usize) -> usize {
            if parent[x] != x {
                parent[x] = find(parent, parent[x]); // path compression
            }
            parent[x]
        }

        let n = strs.len();
        let mut parent: Vec<usize> = (0..n).collect();
        let mut groups = n as i32;
        for i in 0..n {
            for j in i + 1..n {
                if is_similar(strs[i].as_bytes(), strs[j].as_bytes()) {
                    let (root_i, root_j) = (find(&mut parent, i), find(&mut parent, j));
                    if root_i != root_j {
                        parent[root_i] = root_j;
                        groups -= 1; // one fewer independent group after merging
                    }
                }
            }
        }
        groups
    }
}

/**
 * Tests: the Go cases for both versions, a brute-force similarity graph on
 * random anagrams, and LeetCode's largest input.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::union_find::union_find::tests::{Rng, components_brute};

    type Count = fn(Vec<String>) -> i32;
    const METHODS: [(&str, Count); 2] = [
        ("num_similar_groups", Solution::num_similar_groups),
        ("num_similar_groups_uf", Solution::num_similar_groups_uf),
    ];

    /// Equal, or exactly two positions that swap into each other.
    fn similar_brute(a: &[u8], b: &[u8]) -> bool {
        let diff: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
        diff.is_empty() || (diff.len() == 2 && a[diff[0]] == b[diff[1]] && a[diff[1]] == b[diff[0]])
    }

    fn similar_groups_brute(strs: &[String]) -> i32 {
        let mut edges = Vec::new();
        for i in 0..strs.len() {
            for j in i + 1..strs.len() {
                if similar_brute(strs[i].as_bytes(), strs[j].as_bytes()) {
                    edges.push(vec![i as i32, j as i32]);
                }
            }
        }
        components_brute(strs.len(), &edges) as i32
    }

    /// count strings, each base with up to swaps random swaps.
    fn anagrams(rng: &mut Rng, base: &str, count: usize, swaps: u64) -> Vec<String> {
        (0..count)
            .map(|_| {
                let mut b = base.as_bytes().to_vec();
                for _ in 0..rng.below(swaps + 1) {
                    let (x, y) = (
                        rng.below(b.len() as u64) as usize,
                        rng.below(b.len() as u64) as usize,
                    );
                    b.swap(x, y);
                }
                String::from_utf8(b).unwrap()
            })
            .collect()
    }

    #[test]
    fn num_similar_groups() {
        // same cases as Test_numSimilarGroups in go/dsa/union_find/union_find_test.go
        let cases: &[(&[&str], i32)] = &[
            (&["tars", "rats", "arts", "star"], 2),
            (&["omv", "ovm"], 1),
            (&["abc"], 1),
            (&["abc", "abc", "abc"], 1),
            (&["abcd", "dcba"], 2),
            (&["abc", "bac", "bca"], 1),
            (&["abc", "bac", "xyz", "yxz"], 2),
        ];
        for (name, count) in METHODS {
            for &(strs, want) in cases {
                let strs: Vec<String> = strs.iter().map(|s| s.to_string()).collect();
                assert_eq!(count(strs.clone()), want, "{name}({strs:?})");
            }
        }
    }

    #[test]
    fn num_similar_groups_matches_brute() {
        let mut rng = Rng(0xBF58_476D_1CE4_E5B9);
        for _ in 0..3000 {
            let len = rng.between(1, 5) as usize;
            let base = rng.letters(len, b"abc");
            let count = rng.between(1, 6) as usize;
            let strs = anagrams(&mut rng, &base, count, 2);
            let want = similar_groups_brute(&strs);
            for (name, solve) in METHODS {
                assert_eq!(solve(strs.clone()), want, "{name}({strs:?})");
            }
        }
    }

    #[test]
    fn num_similar_groups_large_inputs() {
        // 300 anagrams of a 66-letter word
        let mut rng = Rng(0x6A09_E667_F3BC_C909);
        let base = rng.letters(66, b"abcdefghijklmnopqrstuvwxyz");
        let strs = anagrams(&mut rng, &base, 300, 1);
        let want = similar_groups_brute(&strs);
        for (name, solve) in METHODS {
            assert_eq!(solve(strs.clone()), want, "{name}");
        }
    }
}
