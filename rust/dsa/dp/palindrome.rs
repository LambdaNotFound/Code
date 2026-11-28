pub struct Solution;

impl Solution {
    /**
     * 5. Longest Palindromic Substring
     *
     * Given a string s, find the longest palindromic substring in s. You may assume that the maximum length of s is 1000.
     *
     * DynamicProgramming, Time: O(n^2), Space: O(n^2)
     *     dp[i][j] stores if substring from i to j is palindrome, s[i, j]
     *     dp[i][j] == true if (s[i] == s[j] AND (j - i + 1 <= 2 OR dp[i + 1][j - 1] == true)
     *                                            a, aa, aba        substring[i+1, j-1] is a palindrome
     * translated from go/dsa/dp/palindrome.go
     */
    pub fn longest_palindrome(s: String) -> String {
        let b = s.as_bytes();
        let n = b.len();
        let (mut start, mut length) = (0, 1);
        let mut dp = vec![vec![false; n]; n];

        for j in 0..n {
            for i in 0..=j {
                let len = j - i + 1;
                // len <= 2 is checked first, so j - 1 never underflows
                dp[i][j] = b[i] == b[j] && (len <= 2 || dp[i + 1][j - 1]);

                if dp[i][j] && length < len {
                    (start, length) = (i, len);
                }
            }
        }

        s[start..start + length].to_string()
    }

    // Optimize space complexity, Space: O(n)
    // dp[i] holds row i of the table for the column j - 1 until it is
    // overwritten for column j; i runs upward, so dp[i + 1] is still j - 1's
    //    ->
    //  |           [ i ][ j ]
    //  v [i+1][j-1]
    pub fn longest_palindrome_optimized(s: String) -> String {
        let b = s.as_bytes();
        let n = b.len();
        let (mut start, mut length) = (0, 1);
        let mut dp = vec![false; n];

        for j in 0..n {
            for i in 0..=j {
                let len = j - i + 1;
                dp[i] = b[i] == b[j] && (len <= 2 || dp[i + 1]);

                if dp[i] && length < len {
                    (start, length) = (i, len);
                }
            }
        }

        s[start..start + length].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn longest_palindrome() {
        // same cases as Test_longestPalindrome in go/dsa/dp/palindrome_test.go,
        // then extra edge cases
        let cases: &[(&str, &str, &str)] = &[
            ("case_1", "babad", "bab"), // "aba" is also right; only the length is compared
            ("case_2", "cbbd", "bb"),
            ("single_char", "a", "a"),
            ("all_same", "aaaa", "aaaa"),
            ("entire_string", "racecar", "racecar"),
            ("no_palindrome_longer_than_1", "abcd", "a"),
            ("even_palindrome", "aabb", "aa"),
            ("palindrome_in_middle", "xabacabay", "abacaba"),
            ("two_diff", "ac", "a"),
            ("two_same", "bb", "bb"),
            ("even_at_end", "abb", "bb"),
            ("long_even", "forgeeksskeegfor", "geeksskeeg"),
            ("reverse_lcs_trap", "abacdfgdcaba", "aba"),
        ];
        type Method = fn(String) -> String;
        let methods: &[(&str, Method)] = &[
            ("dp", Solution::longest_palindrome),
            ("optimized", Solution::longest_palindrome_optimized),
        ];
        for &(name, s, want) in cases {
            for &(method, f) in methods {
                let got = f(s.to_string());
                assert!(s.contains(&got), "case {name}, {method}: {got} not in {s}");
                assert!(
                    got.bytes().eq(got.bytes().rev()),
                    "case {name}, {method}: {got} is no palindrome"
                );
                assert_eq!(got.len(), want.len(), "case {name}, {method}: {got}");
            }
        }
    }
}
