//! LeetCode sliding window problems: longest substring with at least k
//! repeating characters, longest substring with at most k distinct characters

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 395. Longest Substring with At Least K Repeating Characters
     *
     * Return the length of the longest substring of s in which every
     * character appears at least k times.
     *
     * A plain window can't tell when to shrink: adding a character can both
     * help and hurt. So fix the number of distinct characters, unique_target,
     * from 1 to 26, and for each run an ordinary window that shrinks whenever
     * it holds more than unique_target kinds. A window counts when it has
     * exactly unique_target kinds, all reaching k. The best substring has some
     * number of kinds, and that pass's window, ending where it ends, holds at
     * least it, so it is found.
     *
     * Time: O(26 × n) = O(n)
     * Space: O(1) — fixed size [i32; 26] array
     * translated from go/dsa/sliding_window/longest_substring.go
     */
    pub fn longest_substring(s: String, k: i32) -> i32 {
        let s = s.as_bytes();
        let mut max_len = 0;
        // fix the number of unique characters in the window
        for unique_target in 1..=26 {
            let mut freq = [0i32; 26];
            let mut unique = 0; // distinct chars in window
            let mut satisfying = 0; // chars with freq >= k
            let mut left = 0;

            for right in 0..s.len() {
                // expand: add s[right]
                let right_idx = (s[right] - b'a') as usize;
                if freq[right_idx] == 0 {
                    unique += 1;
                }
                freq[right_idx] += 1;
                if freq[right_idx] == k {
                    satisfying += 1;
                }

                // shrink: too many unique chars in window
                while unique > unique_target {
                    let left_idx = (s[left] - b'a') as usize;
                    if freq[left_idx] == k {
                        satisfying -= 1;
                    }
                    freq[left_idx] -= 1;
                    if freq[left_idx] == 0 {
                        unique -= 1;
                    }
                    left += 1;
                }

                // record: window has exactly unique_target chars, all satisfying
                if unique == unique_target && satisfying == unique_target {
                    max_len = max_len.max(right + 1 - left);
                }
            }
        }
        max_len as i32
    }

    /**
     * 340. Longest Substring with At Most K Distinct Characters
     *
     * Input: s = "eceba", k = 2
     * Output: 3
     * Explanation: T is "ece" which its length is 3.
     *
     * Input: s = "aa", k = 1
     * Output: 2
     * Explanation: T is "aa" which its length is 2.
     *
     * freq holds the window's characters; when a new one makes k+1 kinds,
     * drop from the left until one kind's count reaches 0.
     *
     * Time: O(n) — both pointers move forward only
     * Space: O(k) — map holds at most k+1 entries before shrinking
     * translated from go/dsa/sliding_window/longest_substring.go
     */
    pub fn length_of_longest_substring_k_distinct(s: String, k: i32) -> i32 {
        let s = s.as_bytes();
        let mut freq: HashMap<u8, i32> = HashMap::new();
        let (mut left, mut max_len) = (0, 0);
        for right in 0..s.len() {
            *freq.entry(s[right]).or_insert(0) += 1;
            while freq.len() > k as usize {
                let count = freq.get_mut(&s[left]).expect("in the window");
                *count -= 1;
                if *count == 0 {
                    freq.remove(&s[left]);
                }
                left += 1;
            }
            max_len = max_len.max(right + 1 - left);
        }
        max_len as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/sliding_window/sliding_window_test.go,
 * checks against divide and conquer (395) and a scan from every start
 * (340), and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn longest_substring() {
        let cases = [
            ("aaabb", 3, 3),
            ("ababbc", 2, 5),
            ("aaabbb", 1, 6),
            ("abcdef", 2, 0),
            ("", 1, 0),
            ("aaaa", 4, 4),
            ("aaa", 4, 0),
            ("ababacb", 3, 0),
            ("abcdefghijklmnopqrstuvwxyz", 1, 26), // needs the 26-kind pass
        ];
        for (text, k, want) in cases {
            assert_eq!(
                Solution::longest_substring(text.to_string(), k),
                want,
                "{text:?} k={k}"
            );
        }
    }

    #[test]
    fn length_of_longest_substring_k_distinct() {
        let cases = [
            ("eceba", 2, 3),
            ("aa", 1, 2),
            ("a", 1, 1),
            ("a", 2, 1),
            ("", 2, 0),
            ("abc", 0, 0),
            ("abc", 10, 3),
            ("abcadcacacaca", 3, 11),
            ("abaccc", 2, 4),
            ("aaaaabbbbbccccc", 2, 10),
            ("abcabcabc", 2, 2),
            ("abababababab", 2, 12),
        ];
        for (text, k, want) in cases {
            assert_eq!(
                Solution::length_of_longest_substring_k_distinct(text.to_string(), k),
                want,
                "{text:?} k={k}"
            );
        }
    }

    /// Splits text at every character that appears fewer than k times in
    /// it, since no valid substring can hold one.
    fn longest_substring_divide(text: &[u8], k: i32) -> i32 {
        let mut counts = [0; 26];
        for &c in text {
            counts[(c - b'a') as usize] += 1;
        }
        if text.iter().all(|&c| counts[(c - b'a') as usize] >= k) {
            return text.len() as i32;
        }
        text.split(|&c| counts[(c - b'a') as usize] < k)
            .map(|part| longest_substring_divide(part, k))
            .max()
            .unwrap_or(0)
    }

    /// Scans forward from every start until k+1 kinds appear.
    fn k_distinct_brute(text: &[u8], k: i32) -> i32 {
        (0..text.len())
            .map(|i| {
                let mut kinds = HashSet::new();
                text[i..]
                    .iter()
                    .take_while(|&&c| {
                        kinds.contains(&c) || (kinds.len() < k as usize && kinds.insert(c))
                    })
                    .count()
            })
            .max()
            .unwrap_or(0) as i32
    }

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn string_upto(&mut self, bound: u64, alphabet: &[u8]) -> String {
            let n = self.below(bound) as usize;
            self.string(n, alphabet)
        }

        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        fn string(&mut self, n: usize, alphabet: &[u8]) -> String {
            (0..n)
                .map(|_| alphabet[self.below(alphabet.len() as u64) as usize] as char)
                .collect()
        }
    }

    #[test]
    fn matches_brute() {
        let mut rng = Rng(395);
        for _ in 0..1000 {
            let text = rng.string_upto(16, b"abcd");
            let k = 1 + rng.below(3) as i32;
            assert_eq!(
                Solution::longest_substring(text.clone(), k),
                longest_substring_divide(text.as_bytes(), k),
                "395 {text:?} k={k}"
            );
            let k = rng.below(4) as i32;
            assert_eq!(
                Solution::length_of_longest_substring_k_distinct(text.clone(), k),
                k_distinct_brute(text.as_bytes(), k),
                "340 {text:?} k={k}"
            );
        }
    }

    #[test]
    fn largest_inputs() {
        // LeetCode's limits: 395 has n <= 10^4 and k <= 10^5; 340 has n <= 5*10^4
        let mut rng = Rng(340);
        let text = rng.string(10_000, b"abcde");
        for k in [1, 3, 2000, 100_000] {
            assert_eq!(
                Solution::longest_substring(text.clone(), k),
                longest_substring_divide(text.as_bytes(), k),
                "395 k={k}"
            );
        }
        let text = rng.string(50_000, b"abcde");
        for k in [0, 1, 3] {
            assert_eq!(
                Solution::length_of_longest_substring_k_distinct(text.clone(), k),
                k_distinct_brute(text.as_bytes(), k),
                "340 k={k}"
            );
        }
        assert_eq!(
            Solution::length_of_longest_substring_k_distinct("ab".repeat(25_000), 2),
            50_000
        );
    }
}
