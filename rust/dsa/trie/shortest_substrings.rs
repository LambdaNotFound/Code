//! LeetCode 3076. Shortest Uncommon Substring in an Array

pub struct Solution;

impl Solution {
    /**
     * 3076. Shortest Uncommon Substring in an Array
     *
     * You are given an array arr of size n consisting of non-empty strings.
     *
     * Find a string array answer of size n such that:
     *
     * answer[i] is the shortest substring of arr[i] that does not occur as a substring in any other string in arr.
     * If multiple such substrings exist, answer[i] should be the lexicographically smallest.
     * And if no such substring exists, answer[i] should be an empty string.
     *
     * Return the array answer.
     *
     * Put every substring of every string into one trie, walking from each
     * start, and count at each node how many different strings reach it;
     * last_seen keeps one string from counting twice. A node with count 1 is
     * a substring of only one string. Then, for each string, walk from each
     * start and stop at the first node with count 1: the shortest unique
     * substring from that start. Keep the shortest of those, the smaller on
     * a tie.
     *
     * Time: O(n·L²), n strings of at most L = 20 letters
     * Space: O(n·L²) trie nodes
     * translated from go/dsa/trie/shortest_substrings.go
     */
    pub fn shortest_substrings(arr: Vec<String>) -> Vec<String> {
        #[derive(Default)]
        struct TrieNode {
            children: [Option<Box<TrieNode>>; 26],
            count: usize, // distinct strings with a substring reaching this node
            last_seen: Option<usize>, // last string that incremented count (dedup guard)
        }

        // Build: insert every substring of every string, walking from every
        // start, so that every root-to-node path is a substring.
        let mut root = TrieNode::default();
        for (str_idx, s) in arr.iter().enumerate() {
            let s = s.as_bytes();
            for start in 0..s.len() {
                let mut node = &mut root;
                for &ch in &s[start..] {
                    node = node.children[(ch - b'a') as usize].get_or_insert_with(Box::default);
                    // count each string once per node, e.g. "abcabc"
                    if node.last_seen != Some(str_idx) {
                        node.count += 1;
                        node.last_seen = Some(str_idx);
                    }
                }
            }
        }

        // Query: for each string, the shortest substring whose node has
        // count 1 (unique to this string), ties broken lexicographically.
        arr.iter()
            .map(|s| {
                let mut best = "";
                for start in 0..s.len() {
                    let mut node = &root;
                    for (end, ch) in s.bytes().enumerate().skip(start) {
                        // the path exists: it was built from this string
                        node = node.children[(ch - b'a') as usize].as_deref().unwrap();
                        if node.count == 1 {
                            let candidate = &s[start..=end];
                            if best.is_empty() || (candidate.len(), candidate) < (best.len(), best)
                            {
                                best = candidate;
                            }
                            break; // longer extensions are still unique but can't be shorter
                        }
                    }
                }
                best.to_string()
            })
            .collect()
    }
}

/**
 * Tests: the Go cases, a brute force that tries every substring, and
 * LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::trie::trie::tests::Rng;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    /// Tries each string's substrings from the shortest up, keeps those
    /// found in no other string, and takes the smallest of the first length
    /// with any.
    fn shortest_substrings_brute(arr: &[String]) -> Vec<String> {
        arr.iter()
            .enumerate()
            .map(|(i, s)| {
                for len in 1..=s.len() {
                    let unique = (0..=s.len() - len)
                        .map(|k| &s[k..k + len])
                        .filter(|sub| {
                            !arr.iter()
                                .enumerate()
                                .any(|(j, o)| j != i && o.contains(sub))
                        })
                        .min();
                    if let Some(sub) = unique {
                        return sub.to_string();
                    }
                }
                String::new()
            })
            .collect()
    }

    fn random_strings(rng: &mut Rng, n: usize, max_len: u64, alphabet: &[u8]) -> Vec<String> {
        (0..n).map(|_| rng.word(alphabet, 1, max_len)).collect()
    }

    #[test]
    fn shortest_substrings() {
        // same cases as Test_shortestSubstrings in go/dsa/trie/shortest_substrings_test.go
        let cases: &[(&[&str], &[&str])] = &[
            (&["cab", "ad", "bad", "c"], &["ab", "", "ba", ""]),
            (&["abc", "bcd", "abcd"], &["", "", "abcd"]),
            (&["abc", "d"], &["a", "d"]),
            (&["abc", "abc"], &["", ""]),
            (&["a", "b", "c"], &["a", "b", "c"]),
            (&["a", "a"], &["", ""]),
            (&["ab", "abc"], &["", "c"]),
            (&["aaa", "bbb"], &["a", "b"]),
            // "c" and "b" are both unique to "cb"; "b" is smaller though it comes later
            (&["cb", "a"], &["b", "a"]),
        ];
        for &(arr, want) in cases {
            assert_eq!(
                Solution::shortest_substrings(strings(arr)),
                strings(want),
                "{arr:?}"
            );
        }
    }

    #[test]
    fn shortest_substrings_matches_brute() {
        let mut rng = Rng(0x94D0_49BB_1331_11EB);
        for _ in 0..3000 {
            let n = 2 + rng.below(5) as usize;
            let arr = random_strings(&mut rng, n, 6, b"ab");
            let want = shortest_substrings_brute(&arr);
            assert_eq!(Solution::shortest_substrings(arr.clone()), want, "{arr:?}");
        }
    }

    #[test]
    fn shortest_substrings_large_inputs() {
        // LeetCode's limits: 100 strings of up to 20 letters, half at full
        // length; a two-letter alphabet makes most short substrings shared
        let mut rng = Rng(0x2127_599B_F432_5C37);
        for alphabet in [&b"ab"[..], b"abcdefghijklmnopqrstuvwxyz"] {
            let mut arr = random_strings(&mut rng, 100, 20, alphabet);
            for s in &mut arr[..50] {
                while s.len() < 20 {
                    s.push(alphabet[0] as char);
                }
            }
            let want = shortest_substrings_brute(&arr);
            assert_eq!(Solution::shortest_substrings(arr), want);
        }
    }
}
