//! LeetCode heap problems: top k frequent elements, and k most frequent words
//! in a sentence

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub struct Solution;

impl Solution {
    /**
     * 347. Top K Frequent Elements
     *
     * follow up: what if there is a stream of words?
     *
     * Count each value, push every (count, value) into a max-heap, and pop k.
     * Better when k is close to the number of distinct values m.
     *
     * Time: O(n + m log m)
     * Space: O(m)
     * translated from go/dsa/heap/top_k_frequent.go
     */
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut count: HashMap<i32, i32> = HashMap::new();
        for num in nums {
            *count.entry(num).or_default() += 1;
        }
        let mut most_first: BinaryHeap<(i32, i32)> =
            count.into_iter().map(|(num, freq)| (freq, num)).collect();
        (0..k)
            .filter_map(|_| most_first.pop().map(|(_, num)| num))
            .collect()
    }

    // top_k_frequent_claude: a min-heap of at most k (count, value) pairs,
    // Reverse on BinaryHeap: a pair past the kth pushes out the least frequent.
    // Time: O(n + m log k)
    // Space: O(m)
    pub fn top_k_frequent_claude(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut count: HashMap<i32, i32> = HashMap::new();
        for num in nums {
            *count.entry(num).or_default() += 1;
        }
        let k = k as usize;
        let mut least_first = BinaryHeap::with_capacity(k + 1);
        for (num, freq) in count {
            least_first.push(Reverse((freq, num)));
            if least_first.len() > k {
                least_first.pop();
            }
        }
        least_first
            .into_iter()
            .map(|Reverse((_, num))| num)
            .collect()
    }
}

/**
 * Given a space-delimited string sentence and an integer k, output a list of
 * the k most frequent words in descending order. Not a LeetCode problem: words
 * are the letters of each space-separated token, with everything else
 * stripped, and ties go in alphabetical order, as in 692.
 *
 * Example: `"    a!@#b!@c    d#@!e!#@f!@    !@x#@yz    d!@#ef$#@!   x#@y!@z$   !@d$#e!f g$@h!i", 2` ⇒ `["def", "xyz"]`
 *
 * Clean each token with sanitize, drop the ones with no letters, and hand the
 * words to 692's heap.
 *
 * Time: O(n + m log k), n the sentence's length and m the distinct words
 * Space: O(n)
 * translated from go/dsa/heap/top_k_frequent.go (topKFrequentWordsInSentence)
 */
pub fn top_k_frequent_words_in_sentence(sentence: &str, k: i32) -> Vec<String> {
    let words = sentence
        .split_whitespace()
        .map(sanitize)
        .filter(|word| !word.is_empty())
        .collect();
    super::top_k_frequent_words::Solution::top_k_frequent(words, k)
}

/// Keep a token's ASCII letters and drop everything else.
pub fn sanitize(word: &str) -> String {
    word.chars().filter(char::is_ascii_alphabetic).collect()
}

/**
 * Tests: Go's cases from go/dsa/heap/top_k_frequent_test.go, and a check of
 * the counts against sorting.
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

    type Version = fn(Vec<i32>, i32) -> Vec<i32>;
    const VERSIONS: [(&str, Version); 2] = [
        ("max_heap", Solution::top_k_frequent),
        ("min_heap", Solution::top_k_frequent_claude),
    ];

    #[test]
    fn top_k_frequent() {
        // same cases as topKFrequentCases in go/dsa/heap/top_k_frequent_test.go, in any order
        let cases: [(&[i32], i32, &[i32]); 7] = [
            (&[1, 1, 1, 2, 2, 3], 2, &[1, 2]),
            (&[1], 1, &[1]),
            (&[5, 5, 5, 5], 1, &[5]),
            (&[1, 2, 3], 3, &[1, 2, 3]),
            (&[-1, -1, -2, -2, -2], 1, &[-2]),
            (&[1, 1, 2, 2], 2, &[1, 2]),
            (&[4, 4, 4, 3, 3, 2], 3, &[2, 3, 4]),
        ];
        for (name, version) in VERSIONS {
            for (nums, k, want) in cases {
                let mut got = version(nums.to_vec(), k);
                got.sort_unstable();
                assert_eq!(got, want, "{name}: {nums:?} k={k}");
            }
        }
    }

    #[test]
    fn top_k_frequent_matches_sorting() {
        // ties at the kth count make several answers right, so compare counts
        let mut next = lcg(347);
        for _ in 0..200 {
            let nums: Vec<i32> = (0..1 + next(20)).map(|_| next(6) as i32).collect();
            let mut count: HashMap<i32, i32> = HashMap::new();
            for &num in &nums {
                *count.entry(num).or_default() += 1;
            }
            let mut counts: Vec<i32> = count.values().copied().collect();
            counts.sort_unstable_by(|a, b| b.cmp(a));
            let k = 1 + next(counts.len() as u64) as usize;
            for (name, version) in VERSIONS {
                let mut got: Vec<i32> = version(nums.clone(), k as i32)
                    .iter()
                    .map(|num| count[num])
                    .collect();
                got.sort_unstable_by(|a, b| b.cmp(a));
                assert_eq!(got, counts[..k], "{name}: {nums:?} k={k}");
            }
        }
    }

    #[test]
    fn sanitize_keeps_letters() {
        // same cases as Test_sanitize in go/dsa/heap/top_k_frequent_test.go
        let cases = [
            ("abc", "abc"),
            ("a!@#b!@c", "abc"),
            ("!@x#@yz", "xyz"),
            ("def!@#", "def"),
            ("!@#$%", ""),
            ("", ""),
            ("AbC", "AbC"), // not in Go's table: capitals are letters too
        ];
        for (word, want) in cases {
            assert_eq!(sanitize(word), want, "{word:?}");
        }
    }

    #[test]
    fn top_k_frequent_words_in_sentence_cases() {
        // same cases as Test_topKFrequentWordsInSentence in go/dsa/heap/top_k_frequent_test.go
        let sentence =
            "    a!@#b!@c    d#@!e!#@f!@    !@x#@yz    d!@#ef$#@!   x#@y!@z$   !@d$#e!f g$@h!i";
        assert_eq!(
            top_k_frequent_words_in_sentence(sentence, 2),
            ["def", "xyz"]
        );
        assert_eq!(
            top_k_frequent_words_in_sentence(sentence, 4),
            ["def", "xyz", "abc", "ghi"]
        ); // ties alphabetical
        assert_eq!(
            top_k_frequent_words_in_sentence("!!! bb a b!b #", 2),
            ["bb", "a"]
        ); // no letters, no word
    }
}
