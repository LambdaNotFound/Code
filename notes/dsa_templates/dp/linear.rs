//! Linear DP: dp\[i\] describes a prefix (or the element at i); the
//! transition looks back a fixed number of steps or over all j < i.

use std::collections::HashSet;

/// Ways to decode digits with 1..26 as letters; dp\[0\] = 1 (empty). 91, 639.
pub fn decode_ways(s: &str) -> u64 {
    let b = s.as_bytes();
    let (mut prev2, mut prev1) = (0, 1); // dp[i-2], dp[i-1]
    for i in 1..=b.len() {
        let mut cur = if b[i - 1] != b'0' { prev1 } else { 0 }; // SLOT: valid last steps
        if i >= 2 {
            let pair = (b[i - 2] - b'0') * 10 + (b[i - 1] - b'0');
            if (10..=26).contains(&pair) {
                cur += prev2;
            }
        }
        (prev2, prev1) = (prev1, cur);
    }
    prev1
}

/// Kadane: the best sum ending at i extends or restarts; answer is the max. 53, 918.
pub fn max_sub_array(nums: &[i32]) -> i32 {
    let (mut ending_here, mut best) = (nums[0], nums[0]);
    for &x in &nums[1..] {
        ending_here = x.max(ending_here + x);
        best = best.max(ending_here);
    }
    best
}

/// Track max and min products ending at i; a negative swaps them. 152.
pub fn max_product(nums: &[i32]) -> i32 {
    let (mut hi, mut lo, mut best) = (nums[0], nums[0], nums[0]);
    for &x in &nums[1..] {
        (hi, lo) = (x.max(hi * x).max(lo * x), x.min(hi * x).min(lo * x));
        best = best.max(hi);
    }
    best
}

/// Bottom-up: dp\[i\] = s\[..i\] splits into words. 139, 140.
pub fn word_break(s: &str, words: &[&str]) -> bool {
    let dict: HashSet<&str> = words.iter().copied().collect();
    let max_len = words.iter().map(|w| w.len()).max().unwrap_or(0);
    let mut dp = vec![false; s.len() + 1];
    dp[0] = true;
    for i in 1..=s.len() {
        dp[i] = (i.saturating_sub(max_len)..i).any(|j| dp[j] && dict.contains(&s[j..i])); // SLOT
    }
    dp[s.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding() {
        let got: Vec<u64> = ["12", "226", "06", "11106", "10"].map(decode_ways).to_vec();
        assert_eq!(got, [2, 3, 0, 2, 1]);
    }

    #[test]
    fn subarrays() {
        assert_eq!(max_sub_array(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(max_sub_array(&[-1]), -1);
        assert_eq!(max_sub_array(&[5, 4, -1, 7, 8]), 23);
        assert_eq!(max_product(&[2, 3, -2, 4]), 6);
        assert_eq!(max_product(&[-2, 0, -1]), 0);
        assert_eq!(max_product(&[-2, 3, -4]), 24);
    }

    #[test]
    fn words() {
        assert!(word_break("leetcode", &["leet", "code"]));
        assert!(!word_break(
            "catsandog",
            &["cats", "dog", "sand", "and", "cat"]
        ));
        assert!(!word_break(&("a".repeat(300) + "b"), &["a", "aa", "aaa"]));
    }
}
