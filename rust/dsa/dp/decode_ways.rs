//! LeetCode DP problems: decode ways

pub struct Solution;

impl Solution {
    /**
     * 91. Decode Ways
     *
     * dp[i] is the number of decode ways for string of length == i
     * goal: dp[len(s)]
     *
     * dp[i] = dp[i-1] if one digit > 0 + dp[i-2] if two digit >= 10 && <= 26
     *
     * The digits are read as bytes. LeetCode promises the answer fits in 32
     * bits, not the counts for shorter prefixes: forty-five 1s then "10"
     * decode in Fib(46) ways, which fits, but the prefix of forty-six 1s has
     * Fib(47), which does not, and would panic in a debug build. The table only adds, so wrapping_add keeps it exact modulo 2³²,
     * and the answer comes out exact.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/dp/decode_ways.go
     */
    pub fn num_decodings(s: String) -> i32 {
        let s = s.as_bytes();
        let mut dp = vec![0i32; s.len() + 1];
        dp[0] = 1;
        dp[1] = i32::from(s[0] != b'0');
        for i in 2..=s.len() {
            if s[i - 1] != b'0' {
                dp[i] = dp[i].wrapping_add(dp[i - 1]);
            }
            if (10..=26).contains(&Self::two_digits(s[i - 2], s[i - 1])) {
                dp[i] = dp[i].wrapping_add(dp[i - 2]);
            }
        }
        dp[s.len()]
    }

    /// The value of two ASCII digits read as one number.
    fn two_digits(tens: u8, ones: u8) -> u8 {
        (tens - b'0') * 10 + (ones - b'0')
    }

    // num_decodings_naive: the recursion top-down, without a cache. Every
    // position is decoded again for each way of reaching it, so the work grows
    // like Fibonacci: in Go, 18 ms for thirty 1s and 2.3 s for forty, where
    // LeetCode allows 100. For comparison only.
    // Time: O(2^n)
    // Space: O(n) for the recursion
    pub fn num_decodings_naive(s: String) -> i32 {
        fn ways(s: &[u8]) -> i32 {
            match s {
                [] => 1,
                [b'0', ..] => 0,
                [_] => 1,
                [a, b, rest @ ..] => {
                    let two = if (10..=26).contains(&Solution::two_digits(*a, *b)) {
                        ways(rest)
                    } else {
                        0
                    };
                    ways(&s[1..]) + two
                }
            }
        }
        ways(s.as_bytes())
    }

    // num_decodings_top_down_memo: the naive recursion with each position's
    // count cached, so each position is decoded once. Every count it caches is
    // the number of ways to finish from a position the answer passes through,
    // so none exceeds the answer and plain addition is safe.
    // Time: O(n)
    // Space: O(n) for the cache and the recursion
    pub fn num_decodings_top_down_memo(s: String) -> i32 {
        fn ways(s: &[u8], pos: usize, memo: &mut [Option<i32>]) -> i32 {
            if pos == s.len() {
                return 1;
            }
            if let Some(count) = memo[pos] {
                return count;
            }
            let mut count = 0;
            if s[pos] != b'0' {
                count += ways(s, pos + 1, memo);
            }
            if pos + 2 <= s.len() && (10..=26).contains(&Solution::two_digits(s[pos], s[pos + 1])) {
                count += ways(s, pos + 2, memo);
            }
            memo[pos] = Some(count);
            count
        }

        let mut memo = vec![None; s.len()];
        ways(s.as_bytes(), 0, &mut memo)
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/decode_ways_test.go, run on every version,
 * plus a check that they agree and LeetCode's longest string.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Decode = fn(String) -> i32;
    const VERSIONS: [(&str, Decode); 3] = [
        ("tabulation", Solution::num_decodings),
        ("naive", Solution::num_decodings_naive),
        ("memo", Solution::num_decodings_top_down_memo),
    ];

    #[test]
    fn num_decodings() {
        // same cases as Test_numDecodings in go/dsa/dp/decode_ways_test.go
        let cases = [
            ("12", 2),  // "AB" or "L"
            ("226", 3), // "BZ", "VF", "BBF"
            ("06", 0),  // 0 maps to no letter
            ("1", 1),
            ("9", 1),
            ("00", 0),
            ("10", 1),    // only "J"
            ("26", 2),    // "BF" or "Z"
            ("27", 1),    // only "BG": 27 > 26
            ("11106", 2), // "AAJF" or "KJF"
            ("1111", 5),
        ];
        for (name, decode) in VERSIONS {
            for (s, want) in cases {
                assert_eq!(decode(s.to_string()), want, "{name}: {s}");
            }
        }
    }

    #[test]
    fn num_decodings_versions_agree() {
        let mut state: u64 = 91;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        let digits = b"0112222333456789"; // more 1s and 2s, so two-digit codes are common
        for _ in 0..300 {
            let s: String = (0..1 + next(20))
                .map(|_| digits[next(digits.len() as u64) as usize] as char)
                .collect();
            let want = Solution::num_decodings_naive(s.clone());
            for (name, decode) in VERSIONS {
                assert_eq!(decode(s.clone()), want, "{name}: {s}");
            }
        }
    }

    #[test]
    fn num_decodings_longest_string() {
        // LeetCode's longest string, 100 characters, kept to an answer that fits
        // in 32 bits: forty 1s decode in Fib(41) ways, and each "10" in one
        let s = "1".repeat(40) + &"10".repeat(30);
        assert_eq!(Solution::num_decodings(s.clone()), 165_580_141);
        assert_eq!(Solution::num_decodings_top_down_memo(s), 165_580_141);
    }

    #[test]
    fn num_decodings_survives_an_overflowing_prefix() {
        // the first forty-six 1s decode in Fib(47) = 2,971,215,073 ways, past
        // i32::MAX; the last of them must pair with the 0, which leaves
        // forty-five free 1s and Fib(46) = 1,836,311,903 ways, which fits
        let s = "1".repeat(45) + "10";
        assert_eq!(Solution::num_decodings(s.clone()), 1_836_311_903);
        assert_eq!(Solution::num_decodings_top_down_memo(s), 1_836_311_903);
    }
}
