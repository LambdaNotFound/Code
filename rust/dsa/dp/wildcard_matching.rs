//! LeetCode DP problems: wildcard matching

pub struct Solution;

impl Solution {
    /**
     * 44. Wildcard Matching
     *
     * Given an input string (s) and a pattern (p), implement wildcard pattern matching with support for '?' and '*' where:
     *
     * '?' Matches any single character.
     * '*' Matches any sequence of characters (including the empty sequence).
     * The matching should cover the entire input string (not partial).
     *
     * State: dp[i][j] = s[..i] matches p[..j]
     *
     * Transitions:
     *   p[j-1] == '*' → dp[i][j-1] (star matches empty) or dp[i-1][j] (star
     *                   consumes s[i-1] and stays, to consume more)
     *   p[j-1] == '?' or p[j-1] == s[i-1] → dp[i-1][j-1]
     * Base: dp[0][0] = true; dp[0][j] = true only if p[..j] is all *s.
     *
     * Time: O(m × n)
     * Space: O(m × n); a rolling row would make it O(n)
     * translated from go/dsa/dp/wildcard_matching.go
     */
    pub fn is_match(s: String, p: String) -> bool {
        let (s, p) = (s.as_bytes(), p.as_bytes());
        let (m, n) = (s.len(), p.len());
        let mut dp = vec![vec![false; n + 1]; m + 1];
        dp[0][0] = true;
        for j in 1..=n {
            dp[0][j] = p[j - 1] == b'*' && dp[0][j - 1];
        }
        for i in 1..=m {
            for j in 1..=n {
                dp[i][j] = match p[j - 1] {
                    b'*' => dp[i][j - 1] || dp[i - 1][j],
                    b'?' => dp[i - 1][j - 1],
                    c => c == s[i - 1] && dp[i - 1][j - 1],
                };
            }
        }
        dp[m][n]
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/wildcard_matching_test.go, a check against
 * plain recursion, and long input.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_match() {
        // same cases as Test_isMatch in go/dsa/dp/wildcard_matching_test.go
        let cases = [
            ("aa", "a", false),
            ("aa", "*", true),
            ("cb", "?a", false),
            ("adceb", "*a*b", true),
            ("acdcb", "a*c?b", false),
            ("", "*", true),
            ("", "", true),
            ("a", "", false),
            ("abc", "a?c", true),
            ("abc", "***", true),
        ];
        for (s, p, want) in cases {
            assert_eq!(
                Solution::is_match(s.to_string(), p.to_string()),
                want,
                "{s:?} {p:?}"
            );
        }
    }

    /// Wildcard matching by plain recursion, without a table.
    fn matches(s: &[u8], p: &[u8]) -> bool {
        match p.split_first() {
            None => s.is_empty(),
            Some((b'*', rest)) => matches(s, rest) || (!s.is_empty() && matches(&s[1..], p)),
            Some((&c, rest)) => !s.is_empty() && (c == b'?' || c == s[0]) && matches(&s[1..], rest),
        }
    }

    #[test]
    fn is_match_matches_recursion() {
        let mut state: u64 = 44;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..500 {
            let s: String = (0..next(9))
                .map(|_| if next(2) == 0 { 'a' } else { 'b' })
                .collect();
            let p: String = (0..next(7))
                .map(|_| ['a', 'b', '?', '*'][next(4) as usize])
                .collect();
            let want = matches(s.as_bytes(), p.as_bytes());
            assert_eq!(
                Solution::is_match(s.clone(), p.clone()),
                want,
                "{s:?} {p:?}"
            );
        }
    }

    #[test]
    fn is_match_largest_input() {
        // LeetCode's longest strings, 2000 each: 4 × 10⁶ table cells
        let s = "ab".repeat(1000);
        assert!(Solution::is_match(s.clone(), "*b".repeat(1000)));
        assert!(!Solution::is_match(s, "*a".repeat(1000)));
    }
}
