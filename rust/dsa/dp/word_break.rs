//! LeetCode DP problems: word break I and II, and a no-reuse follow-up

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /**
     * 139. Word Break
     *
     * Given a non-empty string s and a dictionary wordDict containing a list of non-empty words,
     * determine if s can be segmented into a space-separated sequence of one or more dictionary words.
     *
     * dp[i] is whether the prefix s[..i] splits into words: s[..i] is a word
     * itself, or some dp[j] holds and s[j..i] is a word. A HashSet of &str
     * borrows the dictionary's words, and substrings are looked up as slices.
     *
     * Time: O(n² · L), L the length of the substrings hashed
     * Space: O(n + W), W the total characters in the dictionary
     * translated from go/dsa/dp/word_break.go
     */
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        let words: HashSet<&str> = word_dict.iter().map(String::as_str).collect();
        let n = s.len();
        let mut dp = vec![false; n + 1];
        for i in 1..=n {
            dp[i] = words.contains(&s[..i]) || (1..i).any(|j| dp[j] && words.contains(&s[j..i]));
        }
        dp[n]
    }

    // word_break_char_index: the same table with dp[0] = true as the base
    // case, so the whole-prefix check folds into the loop.
    // Time: O(n² · L)
    // Space: O(n + W)
    pub fn word_break_char_index(s: String, word_dict: Vec<String>) -> bool {
        let words: HashSet<&str> = word_dict.iter().map(String::as_str).collect();
        let mut dp = vec![false; s.len() + 1];
        dp[0] = true;
        for i in 0..s.len() {
            dp[i + 1] = (0..=i).any(|j| dp[j] && words.contains(&s[j..=i]));
        }
        dp[s.len()]
    }

    // word_break_trie: from each reachable position, walk a trie along s and
    // mark every position where a word ends, so no substring is built or
    // hashed. Each node holds 26 children, one per lowercase letter, which
    // LeetCode's words are made of.
    // Time: O(n² + W)
    // Space: O(n + W)
    pub fn word_break_trie(s: String, word_dict: Vec<String>) -> bool {
        #[derive(Default)]
        struct Node {
            next: [Option<Box<Node>>; 26],
            end: bool,
        }

        let mut root = Node::default();
        for word in &word_dict {
            let mut node = &mut root;
            for b in word.bytes() {
                node = node.next[(b - b'a') as usize].get_or_insert_with(Box::default);
            }
            node.end = true;
        }

        let s = s.as_bytes();
        let mut dp = vec![false; s.len() + 1];
        dp[0] = true;
        for i in 0..s.len() {
            if !dp[i] {
                continue;
            }
            let mut node = &root;
            for j in i..s.len() {
                match &node.next[(s[j] - b'a') as usize] {
                    Some(child) => node = child,
                    None => break,
                }
                if node.end {
                    dp[j + 1] = true;
                }
            }
        }
        dp[s.len()]
    }

    // word_break_no_reuse: the follow-up where each listed word can be used
    // only as many times as it appears in the list. The tables above can't
    // track what is used up: for s = "abba" and ["ab", "a", "abb"], spending
    // "a" on s[..1] leaves none for "abb" + "a". So this backtracks with a
    // count of the words left, nesting at most s.len() calls deep.
    //
    // words = ["back", "end", "backe", "front", "start", "back", "nds", "backend"]
    // word_break_no_reuse("backend", words)   → true
    // word_break_no_reuse("frontend", words)  → true
    // word_break_no_reuse("backwards", words) → false
    // word_break_no_reuse("backback", words)  → true: "back" is listed twice
    //
    // Time: O(2ⁿ · n) worst case: 2ⁿ⁻¹ ways to cut s, O(n) for each cut's substrings
    // Space: O(n + W)
    // translated from go/dsa/dp/word_break.go (wordBreakNoReuse)
    pub fn word_break_no_reuse(s: String, words: Vec<String>) -> bool {
        fn backtrack<'a>(s: &'a str, start: usize, left: &mut HashMap<&'a str, i32>) -> bool {
            if start == s.len() {
                return true;
            }
            for end in start + 1..=s.len() {
                let word = &s[start..end];
                if let Some(count) = left.get_mut(word).filter(|count| **count > 0) {
                    *count -= 1;
                    if backtrack(s, end, left) {
                        return true;
                    }
                    *left.get_mut(word).expect("counted above") += 1; // restore on failure
                }
            }
            false
        }

        let mut left: HashMap<&str, i32> = HashMap::new();
        for word in &words {
            *left.entry(word.as_str()).or_default() += 1;
        }
        backtrack(&s, 0, &mut left)
    }

    /**
     * 140. Word Break II
     *
     * Return all such possible sentences in any order.
     *
     * dp[i]: substr of length i, can be break into the words in the dict
     * table[i]: sentences of substr of length i
     *
     * LeetCode names this method word_break too; it takes Go's name,
     * word_break2, to share an impl with 139.
     *
     * Time and Space: O(n² + S × n), S the number of sentences, which can grow
     * exponentially with n; LeetCode caps s at 20 characters
     * translated from go/dsa/dp/word_break.go
     */
    pub fn word_break2(s: String, word_dict: Vec<String>) -> Vec<String> {
        let words: HashSet<&str> = word_dict.iter().map(String::as_str).collect();
        let n = s.len();
        let mut table: Vec<Vec<String>> = vec![Vec::new(); n + 1];
        for i in 1..=n {
            let mut sentences = Vec::new();
            if words.contains(&s[..i]) {
                sentences.push(s[..i].to_string());
            }
            for j in 1..i {
                if words.contains(&s[j..i]) {
                    // an empty table[j] means s[..j] doesn't split, Go's !dp[j]
                    sentences.extend(
                        table[j]
                            .iter()
                            .map(|sentence| format!("{sentence} {}", &s[j..i])),
                    );
                }
            }
            table[i] = sentences;
        }
        std::mem::take(&mut table[n])
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/word_break_test.go, run on every 139
 * version, plus a check that they agree with each other and with 140, and
 * LeetCode's worst case for 139.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Break = fn(String, Vec<String>) -> bool;
    const BREAK: [(&str, Break); 3] = [
        ("prefix", Solution::word_break),
        ("char_index", Solution::word_break_char_index),
        ("trie", Solution::word_break_trie),
    ];

    fn dict(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn word_break() {
        // same cases as Test_wordBreak in go/dsa/dp/word_break_test.go
        let cases: [(&str, &[&str], bool); 9] = [
            ("leetcode", &["leet", "code"], true),
            ("applepenapple", &["apple", "pen"], true),
            ("catsandog", &["cats", "dog", "sand", "and", "cat"], false),
            ("hello", &["hello"], true),
            ("hello", &["world"], false),
            ("aaaa", &["a", "aa"], true),
            ("appleapple", &["apple"], true),
            ("aaab", &["a", "aa", "aaa"], false),
            ("ab", &["a", "b"], true),
        ];
        for (name, brk) in BREAK {
            for (s, words, want) in cases {
                assert_eq!(brk(s.to_string(), dict(words)), want, "{name}: {s}");
            }
        }
    }

    #[test]
    fn word_break2() {
        // same cases as Test_wordBreak2 in go/dsa/dp/word_break_test.go
        let cases: [(&str, &[&str], &[&str]); 5] = [
            (
                "catsanddog",
                &["cat", "cats", "and", "sand", "dog"],
                &["cat sand dog", "cats and dog"],
            ),
            (
                "pineapplepenapple",
                &["apple", "pen", "applepen", "pine", "pineapple"],
                &[
                    "pine apple pen apple",
                    "pine applepen apple",
                    "pineapple pen apple",
                ],
            ),
            ("catsandog", &["cats", "dog", "sand", "and", "cat"], &[]),
            ("hello", &["hello"], &["hello"]),
            ("aa", &["a"], &["a a"]),
        ];
        for (s, words, want) in cases {
            let mut got = Solution::word_break2(s.to_string(), dict(words));
            got.sort();
            assert_eq!(got, want, "{s}");
        }
    }

    #[test]
    fn word_break_versions_agree() {
        let mut state: u64 = 139;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        let word = |max: u64, next: &mut dyn FnMut(u64) -> u64| -> String {
            (0..1 + next(max))
                .map(|_| if next(2) == 0 { 'a' } else { 'b' })
                .collect()
        };
        for _ in 0..300 {
            let words: Vec<String> = (0..1 + next(4)).map(|_| word(3, &mut next)).collect();
            let s = word(12, &mut next);
            let want = Solution::word_break(s.clone(), words.clone());
            for (name, brk) in BREAK {
                assert_eq!(brk(s.clone(), words.clone()), want, "{name}: {s} {words:?}");
            }
            // 140 lists sentences exactly when 139 says one exists
            assert_eq!(
                !Solution::word_break2(s.clone(), words.clone()).is_empty(),
                want,
                "140: {s} {words:?}"
            );
        }
    }

    #[test]
    fn word_break_worst_case() {
        // LeetCode's longest string, 300 characters: a's ending in a b that no
        // word covers, with words of every length up to 10
        let words: Vec<String> = (1..=10).map(|k| "a".repeat(k)).collect();
        for (name, brk) in BREAK {
            assert!(!brk("a".repeat(299) + "b", words.clone()), "{name}");
            assert!(brk("a".repeat(299), words.clone()), "{name}");
        }
    }

    #[test]
    fn word_break_no_reuse() {
        // same cases as Test_wordBreakNoReuse in go/dsa/dp/word_break_test.go
        let follow_up: &[&str] = &[
            "back", "end", "backe", "front", "start", "back", "nds", "backend",
        ];
        let cases: [(&str, &[&str], bool); 12] = [
            ("leetcode", &["leet", "code"], true),
            ("catsandog", &["cats", "dog", "sand", "and", "cat"], false),
            ("hello", &["hello"], true),
            ("hello", &["world"], false),
            ("appleapple", &["apple"], false), // one "apple" only
            ("appleapple", &["apple", "apple"], true),
            ("abba", &["ab", "a", "abb"], true), // "abb" + "a"
            ("backback", &["back"], false),
            ("backback", follow_up, true), // "back" is listed twice
            ("frontend", follow_up, true),
            ("backwards", follow_up, false),
            ("backend", follow_up, true),
        ];
        for (s, words, want) in cases {
            assert_eq!(
                Solution::word_break_no_reuse(s.to_string(), dict(words)),
                want,
                "{s} {words:?}"
            );
        }
    }
}
