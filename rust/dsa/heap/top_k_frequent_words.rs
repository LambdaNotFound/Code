//! LeetCode heap problems: top k frequent words

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub struct Solution;

impl Solution {
    /**
     * 692. Top K Frequent Words
     *
     * Return the answer sorted by the frequency from highest to lowest.
     * Sort the words with the same frequency by their lexicographical order.
     *
     * Count the words, then keep the k best in a heap whose worst is on top.
     * BinaryHeap is a max-heap, and the largest (Reverse(count), word) is the
     * lowest count, the later word on a tie: the worst. Popping past k drops
     * it, and into_sorted_vec puts the k best in order, highest count first
     * and alphabetical on a tie.
     *
     * Time: O(n + m log k), m the distinct words
     * Space: O(m)
     * translated from go/dsa/heap/top_k_frequent_words.go
     */
    pub fn top_k_frequent(words: Vec<String>, k: i32) -> Vec<String> {
        let mut count: HashMap<&str, i32> = HashMap::new();
        for word in &words {
            *count.entry(word).or_default() += 1;
        }
        let k = k as usize;
        let mut worst_first = BinaryHeap::with_capacity(k + 1);
        for (word, freq) in count {
            worst_first.push((Reverse(freq), word));
            if worst_first.len() > k {
                worst_first.pop();
            }
        }
        worst_first
            .into_sorted_vec()
            .into_iter()
            .map(|(_, word)| word.to_string())
            .collect()
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/top_k_frequent_words_test.go, and a
 * check against sorting every word.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn top_k_frequent() {
        // same cases as Test_topKFrequentWords in go/dsa/heap/top_k_frequent_words_test.go
        type Case = (&'static [&'static str], i32, &'static [&'static str]);
        let cases: [Case; 6] = [
            (
                &["i", "love", "leetcode", "i", "love", "coding"],
                2,
                &["i", "love"],
            ),
            (
                &[
                    "the", "day", "is", "sunny", "the", "the", "the", "sunny", "is", "is",
                ],
                4,
                &["the", "is", "sunny", "day"],
            ),
            (&["a"], 1, &["a"]),
            (&["apple", "banana", "apple", "apple"], 1, &["apple"]),
            (&["a", "b", "c", "a", "b", "c"], 2, &["a", "b"]),
            (&["z", "m", "a"], 3, &["a", "m", "z"]),
        ];
        for (words, k, want) in cases {
            assert_eq!(
                Solution::top_k_frequent(strings(words), k),
                strings(want),
                "{words:?} k={k}"
            );
        }
    }

    #[test]
    fn top_k_frequent_matches_sorting() {
        let mut next = lcg(692);
        let vocabulary = ["a", "b", "ab", "ba", "c"];
        for _ in 0..200 {
            let words: Vec<String> = (0..1 + next(15))
                .map(|_| vocabulary[next(5) as usize].to_string())
                .collect();
            let mut count: HashMap<&str, i32> = HashMap::new();
            for word in &words {
                *count.entry(word).or_default() += 1;
            }
            let mut ranked: Vec<&str> = count.keys().copied().collect();
            ranked.sort_by_key(|&w| (Reverse(count[w]), w));
            let k = 1 + next(ranked.len() as u64) as usize;
            assert_eq!(
                Solution::top_k_frequent(words.clone(), k as i32),
                strings(&ranked[..k]),
                "{words:?} k={k}"
            );
        }
    }
}
