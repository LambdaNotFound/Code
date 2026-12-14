//! LeetCode 30 substring with concatenation of all words

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 30. Substring with Concatenation of All Words
     *
     * All words have the same length. Return the start of every substring of
     * s that is the words in some order, each used once.
     *
     * Input: s = "barfoothefoobarman", words = ["foo","bar"]
     *
     * Output: [0,9]
     *
     * A match starts at an offset 0..word_len-1 plus a multiple of word_len,
     * so run one window per offset that moves a whole word at a time.
     * window_freq[w] counts the copies of w still missing (below zero for
     * extras), and needed is how many words are missing in all, so the
     * window matches when needed is 0.
     *
     * window always = words.len() words wide
     * right adds:  s[i .. i+word_len]
     * left drops:  s[i-window_len .. i-window_len+word_len]  (only once window is full)
     *
     * Time: O(word_len × (n + W)), W = words.len(): word_len offsets, each
     *     walking s a word at a time, hashing a word_len-long word per step
     * Space: O(W × word_len) for the counts
     * translated from go/dsa/sliding_window/concatenation_of_all_words.go
     */
    pub fn find_substring(s: String, words: Vec<String>) -> Vec<i32> {
        let mut starts = vec![];
        let mut word_count: HashMap<&str, i32> = HashMap::new();
        for word in &words {
            *word_count.entry(word).or_insert(0) += 1;
        }

        let (word_len, window_len) = (words[0].len(), words[0].len() * words.len());

        for offset in 0..word_len {
            let mut needed = words.len();
            let mut window_freq = word_count.clone(); // copy word_count for this offset's window

            let mut i = offset;
            while i + word_len <= s.len() {
                // add incoming word on the right
                let count = window_freq.entry(&s[i..i + word_len]).or_insert(0);
                if *count > 0 {
                    needed -= 1;
                }
                *count -= 1;

                // remove outgoing word on the left (once window is full);
                // the window's start is drop_pos + word_len
                if i >= offset + window_len {
                    let drop_pos = i - window_len;
                    let count = window_freq
                        .entry(&s[drop_pos..drop_pos + word_len])
                        .or_insert(0);
                    *count += 1;
                    if *count > 0 {
                        needed += 1;
                    }
                }

                if needed == 0 {
                    starts.push((i + word_len - window_len) as i32);
                }
                i += word_len;
            }
        }

        starts
    }
}

/**
 * Tests: Go's cases from go/dsa/sliding_window/sliding_window_test.go, a
 * check against counting the words at every start, and LeetCode's
 * largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn find(text: &str, words: &[&str]) -> Vec<i32> {
        let mut starts = Solution::find_substring(
            text.to_string(),
            words.iter().map(|w| w.to_string()).collect(),
        );
        starts.sort_unstable();
        starts
    }

    /// Checks every start by counting its words.
    fn find_substring_brute(text: &str, words: &[&str]) -> Vec<i32> {
        let (word_len, total) = (words[0].len(), words[0].len() * words.len());
        let mut want: HashMap<&str, i32> = HashMap::new();
        for w in words {
            *want.entry(w).or_insert(0) += 1;
        }
        (0..(text.len() + 1).saturating_sub(total))
            .filter(|&i| {
                let mut have: HashMap<&str, i32> = HashMap::new();
                for j in 0..words.len() {
                    *have
                        .entry(&text[i + j * word_len..i + (j + 1) * word_len])
                        .or_insert(0) += 1;
                }
                have == want
            })
            .map(|i| i as i32)
            .collect()
    }

    #[test]
    fn find_substring() {
        let cases: [(&str, &[&str], &[i32]); 6] = [
            ("barfoothefoobarman", &["foo", "bar"], &[0, 9]),
            (
                "wordgoodgoodgoodbestword",
                &["word", "good", "best", "word"],
                &[],
            ),
            (
                "barfoofoobarthefoobarman",
                &["bar", "foo", "the"],
                &[6, 9, 12],
            ),
            ("aaa", &["a"], &[0, 1, 2]),
            ("aaaa", &["aa", "aa"], &[0]),
            (
                "lingmindraboofooowingdrabo",
                &["fooo", "barr", "wing", "ding", "wing"],
                &[],
            ),
        ];
        for (text, words, want) in cases {
            assert_eq!(find(text, words), want, "{text:?} {words:?}");
        }
    }

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn string_upto(&mut self, bound: u64) -> String {
            let n = self.below(bound) as usize;
            self.string(n)
        }

        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        fn string(&mut self, n: usize) -> String {
            (0..n)
                .map(|_| if self.below(2) == 0 { 'a' } else { 'b' })
                .collect()
        }
    }

    #[test]
    fn matches_brute() {
        let mut rng = Rng(30);
        for _ in 0..1000 {
            let word_len = 1 + rng.below(2) as usize;
            let words: Vec<String> = (0..1 + rng.below(3))
                .map(|_| rng.string(word_len))
                .collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let text = rng.string_upto(16);
            assert_eq!(
                find(&text, &words),
                find_substring_brute(&text, &words),
                "{text:?} {words:?}"
            );
        }
    }

    #[test]
    fn largest_inputs() {
        // LeetCode's limits: s up to 10^4, up to 5000 words of up to 30 letters.
        // 5000 words "a" in a run of 10^4 a's: every start up to 5000 matches.
        let want: Vec<i32> = (0..=5000).collect();
        assert_eq!(find(&"a".repeat(10_000), &["a"; 5000]), want);
        let mut rng = Rng(31);
        let text = rng.string(10_000);
        let words: Vec<String> = (0..6).map(|_| rng.string(2)).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        assert_eq!(find(&text, &words), find_substring_brute(&text, &words));
    }
}
