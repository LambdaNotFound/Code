//! LeetCode DP problems: common subsequences, subarrays and chains

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 1143. Longest Common Subsequence
     *
     * dp[i][j] = length of LCS of text1[..i] and text2[..j]
     *
     * if text1[i-1] == text2[j-1]:
     *   dp[i][j] = dp[i-1][j-1] + 1
     * else:
     *   dp[i][j] = max(dp[i-1][j],   // skip text1[i-1]
     *                  dp[i][j-1])   // skip text2[j-1]
     *
     * Time: O(m × n)
     * Space: O(m × n)
     * translated from go/dsa/dp/lcs.go
     */
    pub fn longest_common_subsequence(text1: String, text2: String) -> i32 {
        let (a, b) = (text1.as_bytes(), text2.as_bytes());
        let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
        for i in 1..=a.len() {
            for j in 1..=b.len() {
                dp[i][j] = if a[i - 1] == b[j - 1] {
                    dp[i - 1][j - 1] + 1
                } else {
                    dp[i - 1][j].max(dp[i][j - 1])
                };
            }
        }
        dp[a.len()][b.len()]
    }

    /**
     * 718. Maximum Length of Repeated Subarray
     *
     * Longest Common Continuous Subarray
     *
     * Given two integer arrays nums1 and nums2, return the maximum length of a subarray that appears
     * in both arrays.
     *
     * dp[i][j] is the length of the longest common suffix of nums1[..i] and
     * nums2[..j], the matching run ending at i, j:
     *
     * if nums1[i-1] == nums2[j-1]:
     *    dp[i][j] = dp[i-1][j-1] + 1   // extend the streak
     * else:
     *    dp[i][j] = 0                  // streak broken — reset
     *
     * Time: O(m × n)
     * Space: O(m × n)
     * translated from go/dsa/dp/lcs.go
     */
    pub fn find_length(nums1: Vec<i32>, nums2: Vec<i32>) -> i32 {
        let mut dp = vec![vec![0; nums2.len() + 1]; nums1.len() + 1];
        let mut best = 0;
        for i in 1..=nums1.len() {
            for j in 1..=nums2.len() {
                if nums1[i - 1] == nums2[j - 1] {
                    dp[i][j] = dp[i - 1][j - 1] + 1;
                    best = best.max(dp[i][j]);
                }
            }
        }
        best
    }

    /**
     * 1048. Longest String Chain
     *
     * Input: words = ["a","b","ba","bca","bda","bdca"]
     * Output: 4
     * Explanation: One of the longest word chains is ["a","ba","bda","bdca"].
     *
     * Sort by length, so every predecessor comes first. chain[word] is the
     * longest chain ending at word: one more than the best of the words left
     * after deleting one of its letters.
     *
     * Time: O(n log n + n × L²), L the longest word, since each of its L
     * deletions builds a string of length L
     * Space: O(n × L)
     * translated from go/dsa/dp/lcs.go
     */
    pub fn longest_str_chain(mut words: Vec<String>) -> i32 {
        words.sort_by_key(String::len);
        let mut chain: HashMap<String, i32> = HashMap::new();
        let mut best = 0;
        for word in words {
            let longest = (0..word.len())
                .filter_map(|i| chain.get(&format!("{}{}", &word[..i], &word[i + 1..])))
                .max()
                .map_or(1, |prev| prev + 1);
            best = best.max(longest);
            chain.insert(word, longest);
        }
        best
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/lcs_test.go, plus LeetCode's longest inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_common_subsequence() {
        let cases = [
            ("abcde", "ace", 3), // LeetCode example 1
            ("abc", "abc", 3),   // LeetCode example 2
            ("abc", "def", 0),   // LeetCode example 3
            ("a", "a", 1),
            ("a", "b", 0),
            ("bsbininm", "jmjkbkjkv", 1),
            ("oxcpqrsvwf", "shmtulqrypy", 2),
            ("abcba", "abcbcba", 5),
        ];
        for (text1, text2, want) in cases {
            assert_eq!(
                Solution::longest_common_subsequence(text1.to_string(), text2.to_string()),
                want,
                "{text1} {text2}"
            );
        }
    }

    #[test]
    fn find_length() {
        let cases: [(&[i32], &[i32], i32); 6] = [
            (&[1, 2, 3, 2, 1], &[3, 2, 1, 4, 7], 3), // LeetCode example 1: [3, 2, 1]
            (&[0, 0, 0, 0, 0], &[0, 0, 0, 0, 0], 5), // LeetCode example 2
            (&[1, 2, 3], &[4, 5, 6], 0),
            (&[1], &[1], 1),
            (&[1, 2, 1, 2], &[2, 1, 2, 1], 3),
            (&[5, 1, 2, 3, 9], &[1, 2, 3], 3),
        ];
        for (nums1, nums2, want) in cases {
            assert_eq!(
                Solution::find_length(nums1.to_vec(), nums2.to_vec()),
                want,
                "{nums1:?} {nums2:?}"
            );
        }
    }

    #[test]
    fn longest_str_chain() {
        let cases: [(&[&str], i32); 5] = [
            (&["a", "b", "ba", "bca", "bda", "bdca"], 4), // LeetCode example 1
            (&["xbc", "pcxbcf", "xb", "cxbc", "pcxbc"], 5), // LeetCode example 2
            (&["abcd", "dbqca"], 1),                      // LeetCode example 3
            (&["a"], 1),
            (&["ab", "abc", "abd", "abcd"], 3),
        ];
        for (words, want) in cases {
            let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            assert_eq!(
                Solution::longest_str_chain(words.clone()),
                want,
                "{words:?}"
            );
        }
    }

    #[test]
    fn lcs_largest_inputs() {
        // LeetCode's longest inputs, 1000 each: 10⁶ table cells
        let text = "abcde".repeat(200);
        assert_eq!(
            Solution::longest_common_subsequence(text.clone(), text.clone()),
            1000
        );
        assert_eq!(
            Solution::longest_common_subsequence(text.clone(), text.replace('c', "z")),
            800
        ); // every c lost

        let nums1: Vec<i32> = (0..1000).map(|i| i % 100).collect();
        let mut nums2 = nums1.clone();
        nums2[500] = -1; // nums1 has no -1, so a match lies in nums2[..500] or nums2[501..]
        assert_eq!(Solution::find_length(nums1.clone(), nums1.clone()), 1000);
        assert_eq!(Solution::find_length(nums1, nums2), 500);

        // 1048's limits: 1000 words of up to 16 letters, one chain of 16
        let words: Vec<String> = (1..=16)
            .map(|k| "abcdefghijklmnop"[..k].to_string())
            .collect();
        assert_eq!(Solution::longest_str_chain(words), 16);
    }
}
