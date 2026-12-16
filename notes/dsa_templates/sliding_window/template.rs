//! Two-index window: right always advances, left advances only to restore
//! the window's condition, so each index enters and leaves once: O(n).
//!
//! It needs a condition that stays true as the window shrinks (or as it
//! grows); negative numbers in a sum break that, see prefix_sum and
//! mono_queue. Strings are walked as bytes. Lines marked SLOT change from
//! problem to problem.

/// Longest substring with at most k distinct bytes: shrink, then record. 340, 159, 3, 424.
pub fn longest_k_distinct(s: &str, k: usize) -> usize {
    let s = s.as_bytes();
    let mut count = [0usize; 256];
    let (mut distinct, mut best, mut left) = (0, 0, 0);
    for (right, &c) in s.iter().enumerate() {
        if count[c as usize] == 0 {
            distinct += 1;
        }
        count[c as usize] += 1;
        while distinct > k {
            // SLOT: window invalid
            count[s[left] as usize] -= 1;
            if count[s[left] as usize] == 0 {
                distinct -= 1;
            }
            left += 1;
        }
        best = best.max(right + 1 - left); // longest: record after shrinking
    }
    best
}

/// Shortest subarray with sum >= target, positives only: record while shrinking. 209.
pub fn min_sub_array_len(target: i32, nums: &[i32]) -> usize {
    let (mut best, mut sum, mut left) = (usize::MAX, 0, 0);
    for (right, &x) in nums.iter().enumerate() {
        sum += x;
        while sum >= target {
            // SLOT: window valid
            best = best.min(right + 1 - left); // shortest: record while shrinking
            sum -= nums[left];
            left += 1;
        }
    }
    if best == usize::MAX { 0 } else { best }
}

/// Shortest substring of s holding all of t with multiplicity. 76, 727.
pub fn min_window(s: &str, t: &str) -> String {
    let b = s.as_bytes();
    let mut need = [0i32; 128]; // < 0 is surplus
    for c in t.bytes() {
        need[c as usize] += 1;
    }
    let mut missing = t.len();
    let mut best: Option<(usize, usize)> = None; // (start, len)
    let mut left = 0;
    for (right, &c) in b.iter().enumerate() {
        if need[c as usize] > 0 {
            missing -= 1;
        }
        need[c as usize] -= 1;
        while missing == 0 {
            let len = right + 1 - left;
            if !matches!(best, Some((_, l)) if l <= len) {
                best = Some((left, len));
            }
            need[b[left] as usize] += 1;
            if need[b[left] as usize] > 0 {
                missing += 1; // gave up a byte the window needed
            }
            left += 1;
        }
    }
    best.map_or(String::new(), |(start, len)| {
        s[start..start + len].to_string()
    })
}

/// Start indices of anagrams of p in s: a fixed window of p.len(). 438, 567.
pub fn find_anagrams(s: &str, p: &str) -> Vec<usize> {
    let (s, p) = (s.as_bytes(), p.as_bytes());
    let mut want = [0u32; 26];
    for &c in p {
        want[(c - b'a') as usize] += 1;
    }
    let mut window = [0u32; 26];
    let mut out = Vec::new();
    for (i, &c) in s.iter().enumerate() {
        window[(c - b'a') as usize] += 1;
        if i >= p.len() {
            window[(s[i - p.len()] - b'a') as usize] -= 1;
        }
        if window == want {
            // SLOT: what a full window must satisfy
            out.push(i + 1 - p.len());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest() {
        assert_eq!(longest_k_distinct("eceba", 2), 3);
        assert_eq!(longest_k_distinct("aa", 1), 2);
        assert_eq!(longest_k_distinct("abc", 0), 0);
    }

    #[test]
    fn shortest() {
        assert_eq!(min_sub_array_len(7, &[2, 3, 1, 2, 4, 3]), 2);
        assert_eq!(min_sub_array_len(4, &[1, 4, 4]), 1);
        assert_eq!(min_sub_array_len(11, &[1, 1, 1, 1]), 0);
        assert_eq!(min_window("ADOBECODEBANC", "ABC"), "BANC");
        assert_eq!(min_window("a", "a"), "a");
        assert_eq!(min_window("a", "aa"), "");
    }

    #[test]
    fn fixed() {
        assert_eq!(find_anagrams("cbaebabacd", "abc"), [0, 6]);
        assert_eq!(find_anagrams("abab", "ab"), [0, 1, 2]);
        assert!(find_anagrams("a", "ab").is_empty());
    }
}
