//! Top-down DP: a recursive function over a small state, each state's
//! answer cached the first time it is computed.
//!
//! Closures can't call themselves, so the recursion is a nested `fn` that
//! takes the memo as `&mut`. A dense integer state gets a
//! `Vec<Option<T>>`; a sparse or composite one gets a `HashMap`. Lines
//! marked SLOT change from problem to problem.

use std::collections::{HashMap, HashSet};

/// Ways to climb n steps taking 1 or 2 at a time. 70, 746, 509.
pub fn climb_stairs(n: i32) -> i32 {
    fn ways(i: usize, memo: &mut [Option<i32>]) -> i32 {
        if i <= 1 {
            return 1; // SLOT: base cases
        }
        if let Some(v) = memo[i] {
            return v;
        }
        let v = ways(i - 1, memo) + ways(i - 2, memo); // SLOT: recurrence
        memo[i] = Some(v);
        v
    }
    let n = n as usize;
    ways(n, &mut vec![None; n + 1])
}

/// Whether s splits into dictionary words; state = start index. 139, 140, 472.
pub fn word_break(s: &str, words: &[&str]) -> bool {
    fn can(s: &str, i: usize, dict: &HashSet<&str>, memo: &mut [Option<bool>]) -> bool {
        if i == s.len() {
            return true;
        }
        if let Some(v) = memo[i] {
            return v;
        }
        let v = (i + 1..=s.len()).any(|j| dict.contains(&s[i..j]) && can(s, j, dict, memo)); // SLOT
        memo[i] = Some(v);
        v
    }
    let dict: HashSet<&str> = words.iter().copied().collect();
    can(s, 0, &dict, &mut vec![None; s.len()])
}

/// Right/down paths across an m x n grid; a 2-D state in a HashMap. 62, 63, 64.
pub fn unique_paths(m: i32, n: i32) -> i32 {
    fn paths(r: usize, c: usize, memo: &mut HashMap<(usize, usize), i32>) -> i32 {
        if r == 0 || c == 0 {
            return 1;
        }
        // No entry() here: the recursion needs the map while the entry
        // would still borrow it.
        if let Some(&v) = memo.get(&(r, c)) {
            return v;
        }
        let v = paths(r - 1, c, memo) + paths(r, c - 1, memo);
        memo.insert((r, c), v);
        v
    }
    paths(m as usize - 1, n as usize - 1, &mut HashMap::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stairs() {
        assert_eq!(climb_stairs(2), 2);
        assert_eq!(climb_stairs(5), 8);
        assert_eq!(climb_stairs(45), 1_836_311_903);
    }

    #[test]
    fn words() {
        assert!(word_break("leetcode", &["leet", "code"]));
        assert!(!word_break(
            "catsandog",
            &["cats", "dog", "sand", "and", "cat"]
        ));
        // Exponential without the memo.
        let s = "a".repeat(200) + "b";
        assert!(!word_break(&s, &["a", "aa", "aaa", "aaaa"]));
    }

    #[test]
    fn grid() {
        assert_eq!(unique_paths(3, 7), 28);
        assert_eq!(unique_paths(3, 2), 3);
    }
}
