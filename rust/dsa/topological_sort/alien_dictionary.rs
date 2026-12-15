//! LeetCode 269. Alien Dictionary, by Kahn's algorithm and by DFS

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 269. Alien Dictionary
     *
     * An alien language uses the English letters in an unknown order, and
     * words is sorted lexicographically by its rules. Return its letters in
     * that order (any one, if several fit), or "" if no order fits.
     *
     * A string a is lexicographically smaller than a string b if either of the following is true:
     *     a). The first letter where they differ is smaller in a than in b.
     *     b). a is a prefix of b and a.length < b.length.
     *
     * invalid lex order: words=["aaa", "aa", "a"]
     *
     * Each pair of adjacent words gives at most one rule: at their first
     * differing letter, the first word's letter comes first. A longer word
     * before its own prefix fits no order. Then Kahn's algorithm over the
     * letters, appending each letter as it leaves the queue.
     *
     * Time:
     * Step 1 - collect chars:     O(C)    iterate every character in every word
     * Step 2 - extract rules:     O(C)    compare adjacent words, total chars compared ≤ C
     * Step 3 - compute indegree:  O(U)    U = unique chars ≤ 26, edges ≤ U²
     * Step 4 - Kahn's BFS:        O(V+E)  V = unique chars ≤ 26, E = edges ≤ U²
     * ─────────────────────────────────────────────────────
     * total:                      O(C)    dominated by word scanning
     *
     * Space:
     * present:    O(26)
     * adj_list:   O(U + E) ≤ O(26 + 26²)
     * indegree:   O(26)
     * queue:      O(U) ≤ O(26)
     * result:     O(U) ≤ O(26)
     *
     *       Complexity    Bottleneck
     * Time  O(C)          scanning input words
     * Space O(1)          bounded by alphabet size 26
     * translated from go/dsa/topological_sort/alien_dictionary.go
     */
    pub fn alien_order(words: Vec<String>) -> String {
        // Step 1: collect all unique characters
        let mut present = [false; 26];
        for word in &words {
            for b in word.bytes() {
                present[(b - b'a') as usize] = true;
            }
        }

        // Step 2: extract ordering rules by comparing adjacent words
        let mut adj_list: Vec<Vec<usize>> = vec![Vec::new(); 26];
        for pair in words.windows(2) {
            let (w1, w2) = (pair[0].as_bytes(), pair[1].as_bytes());
            match w1.iter().zip(w2).position(|(a, b)| a != b) {
                Some(j) => adj_list[(w1[j] - b'a') as usize].push((w2[j] - b'a') as usize),
                None if w1.len() > w2.len() => return String::new(), // w2 is a prefix of w1: invalid
                None => {}
            }
        }

        // Step 3: compute indegree for each character
        let mut indegree = [0; 26];
        for neighbors in &adj_list {
            for &neighbor in neighbors {
                indegree[neighbor] += 1;
            }
        }

        // Step 4: topological sort via Kahn's algorithm,
        // seeded with every zero-indegree character
        let mut queue: VecDeque<usize> = (0..26)
            .filter(|&c| present[c] && indegree[c] == 0)
            .collect();
        let mut result = String::new();
        while let Some(c) = queue.pop_front() {
            result.push((b'a' + c as u8) as char);
            for &neighbor in &adj_list[c] {
                indegree[neighbor] -= 1;
                if indegree[neighbor] == 0 {
                    queue.push_back(neighbor);
                }
            }
        }

        if result.len() != present.iter().filter(|&&p| p).count() {
            return String::new();
        }
        result
    }

    // alien_order_dfs takes the same rules and sorts the letters by DFS
    // instead. A letter is appended only after every letter it must precede
    // (post-order), so the reversed result is an order. Reaching a letter
    // that is still on the DFS path means a cycle. The DFS is at most 26
    // calls deep.
    //
    // Time: O(C), as above: the DFS is O(V+E) with V ≤ 26, E ≤ 26²
    // Space: O(1), bounded by the alphabet
    pub fn alien_order_dfs(words: Vec<String>) -> String {
        // three states: 0 = unvisited, 1 = visiting (on the DFS path),
        // 2 = visited (fully processed)
        fn dfs(
            c: usize,
            adj_list: &[Vec<usize>],
            state: &mut [u8; 26],
            result: &mut Vec<u8>,
        ) -> bool {
            if state[c] == 1 {
                return false; // currently in stack = cycle detected
            }
            if state[c] == 2 {
                return true; // already fully processed — skip
            }
            state[c] = 1; // mark as visiting
            for &neighbor in &adj_list[c] {
                if !dfs(neighbor, adj_list, state, result) {
                    return false;
                }
            }
            state[c] = 2; // mark as fully visited — post order
            result.push(b'a' + c as u8); // append AFTER all dependencies explored
            true
        }

        // Step 1: collect all unique characters
        let mut present = [false; 26];
        for word in &words {
            for b in word.bytes() {
                present[(b - b'a') as usize] = true;
            }
        }

        // Step 2: extract ordering rules by comparing adjacent words
        let mut adj_list: Vec<Vec<usize>> = vec![Vec::new(); 26];
        for pair in words.windows(2) {
            let (w1, w2) = (pair[0].as_bytes(), pair[1].as_bytes());
            match w1.iter().zip(w2).position(|(a, b)| a != b) {
                Some(j) => adj_list[(w1[j] - b'a') as usize].push((w2[j] - b'a') as usize),
                // invalid: "apple" before "app" is impossible
                None if w1.len() > w2.len() => return String::new(),
                None => {}
            }
        }

        // Step 3: DFS topological sort
        let mut state = [0u8; 26];
        let mut result = Vec::with_capacity(26);
        for (c, &is_present) in present.iter().enumerate() {
            if is_present && !dfs(c, &adj_list, &mut state, &mut result) {
                return String::new();
            }
        }

        // reverse post-order to get topological order
        result.reverse();
        String::from_utf8(result).unwrap()
    }
}

/**
 * Tests: the Go cases, a brute force over every ordering of up to five
 * letters, and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::topological_sort::topological_sort::tests::Rng;

    type Solve = fn(Vec<String>) -> String;
    const METHODS: [(&str, Solve); 2] = [
        ("alien_order", Solution::alien_order),
        ("alien_order_dfs", Solution::alien_order_dfs),
    ];

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    /// Is words sorted when letters rank by their place in order? Whole
    /// words compare: the first differing letter decides, and a word sorts
    /// after its own prefix.
    fn sorted_under(order: &[u8], words: &[String]) -> bool {
        let mut rank = [usize::MAX; 26];
        for (i, &c) in order.iter().enumerate() {
            rank[(c - b'a') as usize] = i;
        }
        let key =
            |w: &String| -> Vec<usize> { w.bytes().map(|c| rank[(c - b'a') as usize]).collect() };
        words.windows(2).all(|p| key(&p[0]) <= key(&p[1]))
    }

    /// the distinct letters of words, sorted
    fn letters_of(words: &[String]) -> Vec<u8> {
        let mut letters: Vec<u8> = words.iter().flat_map(|w| w.bytes()).collect();
        letters.sort_unstable();
        letters.dedup();
        letters
    }

    /// result holds each letter of words exactly once and nothing else,
    /// and words is sorted under it.
    fn assert_valid_alien_order(words: &[String], result: &str) {
        let mut got = result.as_bytes().to_vec();
        got.sort_unstable();
        assert_eq!(got, letters_of(words), "{words:?}: {result:?}");
        assert!(
            sorted_under(result.as_bytes(), words),
            "{words:?}: {result:?}"
        );
    }

    /// Does any ordering of the words' letters sort the words?
    fn alien_order_brute(words: &[String]) -> bool {
        fn permute(k: usize, letters: &mut Vec<u8>, words: &[String]) -> bool {
            if k == letters.len() {
                return sorted_under(letters, words);
            }
            for i in k..letters.len() {
                letters.swap(k, i);
                let found = permute(k + 1, letters, words);
                letters.swap(k, i);
                if found {
                    return true;
                }
            }
            false
        }
        permute(0, &mut letters_of(words), words)
    }

    #[test]
    fn alien_order() {
        // same cases as Test_alienOrder in go/dsa/topological_sort/alien_dictionary_test.go
        let cases: &[(&[&str], bool)] = &[
            (&["z", "x"], false),
            (&["z", "x", "z"], true),
            (&["abc", "ab"], true),
            (&["aaa", "aa", "a"], true),
            (&["ab", "abc"], false),
            (&["abc"], false),
            (&["aa", "aa"], false),
            (&["a", "b", "c"], false),
            // letters that appear only after the first difference still count
            (&["ac", "bd"], false),
            // the same rule twice, from two pairs
            (&["ab", "b", "ca", "cb"], false),
            (&["ab", "bc", "ca", "ab"], true),
        ];
        for (name, solve) in METHODS {
            for &(words, expect_empty) in cases {
                let got = solve(strings(words));
                if expect_empty {
                    assert_eq!(got, "", "{name} {words:?}");
                } else {
                    assert_valid_alien_order(&strings(words), &got);
                }
            }
            // the rules fix the whole order: w<e, e<r, r<t, t<f
            assert_eq!(
                solve(strings(&["wrt", "wrf", "er", "ett", "rftt"])),
                "wertf",
                "{name}"
            );
        }
    }

    #[test]
    fn alien_order_matches_brute() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        let (mut empty, mut non_empty) = (0, 0);
        for _ in 0..3000 {
            let alphabet = rng.between(1, 5) as u64;
            let words: Vec<String> = (0..rng.between(1, 6))
                .map(|_| {
                    (0..rng.between(1, 4))
                        .map(|_| (b'a' + rng.below(alphabet) as u8) as char)
                        .collect()
                })
                .collect();
            let possible = alien_order_brute(&words);
            if possible {
                non_empty += 1;
            } else {
                empty += 1;
            }
            for (name, solve) in METHODS {
                let got = solve(words.clone());
                if possible {
                    assert_valid_alien_order(&words, &got);
                } else {
                    assert_eq!(got, "", "{name} {words:?}");
                }
            }
        }
        // both outcomes must be exercised
        assert!(empty > 500 && non_empty > 500, "{empty} {non_empty}");
    }

    #[test]
    fn alien_order_large_inputs() {
        let mut rng = Rng(0xBF58_476D_1CE4_E5B9);
        let mut order: Vec<u8> = (b'a'..=b'z').collect();
        rng.shuffle(&mut order);
        let mut rank = [0; 26];
        for (i, &c) in order.iter().enumerate() {
            rank[(c - b'a') as usize] = i;
        }

        // 26 one-letter words in the alien order force that exact order
        let single: Vec<String> = order.iter().map(|&c| (c as char).to_string()).collect();

        // LeetCode's limits: 100 words of 100 letters, sorted under the order
        let mut words: Vec<String> = (0..100)
            .map(|_| {
                (0..100)
                    .map(|_| order[rng.below(26) as usize] as char)
                    .collect()
            })
            .collect();
        words.sort_by_key(|w| {
            w.bytes()
                .map(|c| rank[(c - b'a') as usize])
                .collect::<Vec<_>>()
        });

        // Repeating the first word after the 99th closes a cycle: adjacent
        // pairs chain words[0][0] up to words[98][0], then the last pair puts
        // words[98][0] before words[0][0].
        assert_ne!(words[0].as_bytes()[0], words[98].as_bytes()[0]);
        let mut broken = words[..99].to_vec();
        broken.push(words[0].clone());

        for (name, solve) in METHODS {
            assert_eq!(solve(single.clone()).as_bytes(), order.as_slice(), "{name}");
            assert_valid_alien_order(&words, &solve(words.clone()));
            assert_eq!(solve(broken.clone()), "", "{name}");
        }
    }
}
