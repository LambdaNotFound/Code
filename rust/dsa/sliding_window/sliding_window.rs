//! LeetCode sliding window problems: longest substring without repeating
//! characters, minimum window substring, longest repeating character
//! replacement, find all anagrams in a string, minimum size subarray sum,
//! high-access employees, contains duplicate II, max consecutive ones III

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 3. Longest Substring Without Repeating Characters
     *
     * Find the length of the longest substring of s with no repeated
     * character.
     *
     * Grow the window [left, right] one character at a time, counting each
     * character in freq. When the new character's count reaches 2, move left
     * past its earlier copy: the window is repeat-free again, and any longer
     * window ending at right would hold the repeat. LeetCode's s is ASCII,
     * so freq is an array over bytes.
     *
     * Time: O(n), each pointer moves forward only
     * Space: O(1) — bounded by alphabet size, not input length
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn length_of_longest_substring(s: String) -> i32 {
        let s = s.as_bytes();
        let mut freq = [0; 128];
        let (mut left, mut max_len) = (0, 0);
        for (right, &char) in s.iter().enumerate() {
            freq[char as usize] += 1;
            while freq[char as usize] > 1 {
                freq[s[left] as usize] -= 1;
                left += 1;
            }
            max_len = max_len.max(right + 1 - left);
        }
        max_len as i32
    }

    // length_of_longest_substring_rune handles multi-byte Unicode characters
    // correctly by operating on chars instead of bytes.
    pub fn length_of_longest_substring_rune(s: String) -> i32 {
        let chars: Vec<char> = s.chars().collect();
        let mut freq: HashMap<char, i32> = HashMap::new();
        let (mut left, mut max_len) = (0, 0);
        for (right, &char) in chars.iter().enumerate() {
            *freq.entry(char).or_insert(0) += 1;
            while freq[&char] > 1 {
                *freq.get_mut(&chars[left]).expect("in the window") -= 1;
                left += 1;
            }
            max_len = max_len.max(right + 1 - left);
        }
        max_len as i32
    }

    /**
     * 76. Minimum Window Substring
     *
     * Return the shortest substring of s that contains every character of t,
     * duplicates included, or "" if there is none.
     *
     * freq[c] counts the copies of c the window still needs; it goes below
     * zero for surplus copies and for characters t doesn't have. needed is
     * the total still missing. Grow right; once needed is 0, drop surplus
     * from the left, record the window, then drop one required character so
     * the window falls short again, and keep growing.
     *
     * Time: O(n + m) where n = len(s) and m = len(t)
     * Space: O(1), one count per character of the alphabet
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn min_window(s: String, t: String) -> String {
        let bytes = s.as_bytes();
        let mut freq = [0i32; 128];
        for &c in t.as_bytes() {
            freq[c as usize] += 1;
        }

        let (mut best, mut needed, mut left) = (None::<(usize, usize)>, t.len(), 0);
        for right in 0..bytes.len() {
            freq[bytes[right] as usize] -= 1;
            if freq[bytes[right] as usize] >= 0 {
                needed -= 1;
            }
            while needed == 0 {
                // shrink past non-required chars first
                while freq[bytes[left] as usize] < 0 {
                    freq[bytes[left] as usize] += 1;
                    left += 1;
                }
                // now s[left] is a required char — record window
                if best.is_none_or(|(start, end)| right + 1 - left < end - start) {
                    best = Some((left, right + 1));
                }
                // invalidate window by removing s[left]
                freq[bytes[left] as usize] += 1;
                needed += 1;
                left += 1;
            }
        }
        best.map_or_else(String::new, |(start, end)| s[start..end].to_string())
    }

    /**
     * 424. Longest Repeating Character Replacement
     *
     * You are given a string s and an integer k. You can choose any character of the string and
     * change it to any other uppercase English character. You can perform this operation at most k times.
     * Return the length of the longest substring of one repeated letter you
     * can get.
     *
     * Input:  "AABABBA", 1,
     * Output: 4
     *
     * A window is valid when its length minus its most frequent letter's
     * count is at most k. The window never shrinks: when it turns invalid it
     * slides one step right, keeping its length, since only a longer valid
     * window can beat the best so far. So max_freq never has to come down: a
     * stale max_freq only keeps the window at a length already reached, and
     * growing past it takes a letter count above the old max_freq.
     *
     * Time: O(n)
     * Space: O(1), 26 counts
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn character_replacement(s: String, k: i32) -> i32 {
        let s = s.as_bytes();
        let k = k as usize;
        let mut freq = [0usize; 26];
        let (mut max_freq, mut max_len, mut left) = (0, 0, 0);
        for right in 0..s.len() {
            freq[(s[right] - b'A') as usize] += 1;
            max_freq = max_freq.max(freq[(s[right] - b'A') as usize]);

            // window is invalid: shrink by exactly one step
            if right + 1 - left > k + max_freq {
                freq[(s[left] - b'A') as usize] -= 1;
                left += 1;
            }

            max_len = max_len.max(right + 1 - left);
        }
        max_len as i32
    }

    /**
     * 438. Find All Anagrams in a String
     *
     * Given two strings s and p, return an array of all the start
     * indices of p's anagrams in s.
     *
     * freq counts the characters of p the window hasn't used. Add s[right];
     * if that overdraws its count, drop characters from the left until it
     * doesn't, so the window is always part of an anagram of p. A window as
     * long as p is then a whole anagram: record its start and drop its first
     * character.
     *
     * Time: O(n + m) where n = len(s) and m = len(p)
     * Space: O(1), one count per character of the alphabet
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
        let s = s.as_bytes();
        let mut freq = [0i32; 26]; // tracks char within the window
        for &c in p.as_bytes() {
            freq[(c - b'a') as usize] += 1;
        }

        let mut res = vec![];
        let mut left = 0;
        for right in 0..s.len() {
            let char = (s[right] - b'a') as usize;
            freq[char] -= 1;
            // shrink until window is valid again
            while freq[char] < 0 {
                freq[(s[left] - b'a') as usize] += 1;
                left += 1;
            }
            if right + 1 - left == p.len() {
                res.push(left as i32);
                freq[(s[left] - b'a') as usize] += 1;
                left += 1;
            }
        }
        res
    }

    /**
     * 209. Minimum Size Subarray Sum
     *
     * Return the minimal length of a subarray of the positive nums whose sum
     * is at least target, or 0 if there is none.
     *
     * Every number is positive, so growing the window only raises its sum and
     * shrinking only lowers it. Grow right; while the sum reaches target,
     * record the length and shrink from the left. The sum stays within i32:
     * 10^5 numbers of at most 10^4.
     *
     * Time: O(n), each pointer moves forward only
     * Space: O(1)
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        let (mut min_len, mut sum, mut left) = (usize::MAX, 0, 0);
        for right in 0..nums.len() {
            sum += nums[right];

            while sum >= target {
                min_len = min_len.min(right + 1 - left);

                sum -= nums[left];
                left += 1;
            }
        }

        if min_len == usize::MAX {
            0
        } else {
            min_len as i32
        }
    }

    /**
     * 2933. High-Access Employees
     *
     * An employee is high-access if they used the system three or more times
     * within one hour; times exactly an hour apart don't count. Return them in
     * any order. Times are "HHMM" strings within one day.
     *
     * Input: access_times = [["a","0549"],["b","0457"],["a","0532"],["a","0621"],["b","0540"]]
     * Output: ["a"]
     * Explanation: "a" has three access times in the one-hour period of [05:32, 06:31] which are 05:32, 05:49, and 06:21.
     * But "b" does not have more than two access times at all.
     * So the answer is ["a"].
     *
     * Sort each employee's times: three accesses fit in an hour exactly when
     * some window of three sorted times, times[i+2] - times[i], spans under an
     * hour. As HHMM integers, under an hour is a difference below 100: within
     * one hour both differences are the minutes; an hour later, both tests
     * hold exactly when the minutes went down; two hours or more, neither does.
     *
     * Time: O(n log n) for the sorts
     * Space: O(n)
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn find_high_access_employees(access_times: Vec<Vec<String>>) -> Vec<String> {
        // group and parse access times by employee name
        let mut times_by_employee: HashMap<&str, Vec<i32>> = HashMap::new();
        for entry in &access_times {
            let time = entry[1].parse().expect("HHMM digits");
            times_by_employee.entry(&entry[0]).or_default().push(time);
        }

        let mut high_access = vec![];
        for (name, mut times) in times_by_employee {
            times.sort_unstable();
            // sliding window of size 3 — check if 3 accesses fit within 1 hour
            if times.windows(3).any(|w| w[2] - w[0] < 100) {
                high_access.push(name.to_string());
            }
        }
        high_access
    }

    /**
     * 219. Contains Duplicate II
     *
     * Return whether two equal values sit at most k positions apart.
     *
     * Remember where each value was last seen: of the earlier copies, only
     * the nearest can be within k.
     *
     * Time: O(n)
     * Space: O(n) for last_seen_at
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
        let mut last_seen_at = HashMap::new();
        for (i, num) in nums.into_iter().enumerate() {
            if let Some(last_idx) = last_seen_at.insert(num, i)
                && i - last_idx <= k as usize
            {
                return true;
            }
        }
        false
    }

    /**
     * 1004. Max Consecutive Ones III
     *
     * Given a binary array nums and an integer k, return the longest run of
     * 1s possible after flipping at most k 0s.
     *
     * Input: nums = [1,1,1,0,0,0,1,1,1,1,0], k = 2
     * Output: 6
     *
     * count is the flips the window has left. As in 424, the window never
     * shrinks: when a 0 overdraws count, the window slides one step right,
     * taking back left's flip if left was a 0, so its length stays the best
     * found so far.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/sliding_window/sliding_window.go
     */
    pub fn longest_ones(nums: Vec<i32>, k: i32) -> i32 {
        let (mut left, mut max_len, mut count) = (0, 0, k);
        for right in 0..nums.len() {
            if nums[right] == 0 {
                count -= 1;
            }
            if count < 0 {
                if nums[left] == 0 {
                    count += 1;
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
 * checks against brute force or a second method, and LeetCode's largest
 * inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn s(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn length_of_longest_substring() {
        for (text, want) in [
            ("abcabcbb", 3),
            ("bbbbb", 1),
            ("pwwkew", 3),
            ("abc!@#abc", 6),
            ("", 0),
        ] {
            assert_eq!(
                Solution::length_of_longest_substring(s(text)),
                want,
                "{text:?}"
            );
            assert_eq!(
                Solution::length_of_longest_substring_rune(s(text)),
                want,
                "{text:?}"
            );
        }
        // multi-byte chars — the rune version handles them correctly
        assert_eq!(Solution::length_of_longest_substring_rune(s("你好世界")), 4);
    }

    #[test]
    fn min_window() {
        let cases = [
            ("ADOBECODEBANC", "ABC", "BANC"),
            ("a", "a", "a"),
            ("a", "aa", ""),
            ("ABCDE", "AA", ""),
            ("AB", "ABC", ""),
            ("BBBBBBAABC", "ABC", "ABC"),
            ("BCABC", "ABC", "BCA"), // ties: the leftmost
        ];
        for (text, t, want) in cases {
            assert_eq!(Solution::min_window(s(text), s(t)), want, "{text:?} {t:?}");
        }
    }

    #[test]
    fn min_sub_array_len() {
        for (target, nums, want) in [
            (7, vec![2, 3, 1, 2, 4, 3], 2),
            (4, vec![1, 4, 4], 1),
            (11, vec![1; 8], 0),
        ] {
            assert_eq!(
                Solution::min_sub_array_len(target, nums.clone()),
                want,
                "{nums:?} {target}"
            );
        }
    }

    #[test]
    fn find_anagrams() {
        let cases: [(&str, &str, &[i32]); 5] = [
            ("cbaebabacd", "abc", &[0, 6]),
            ("abab", "ab", &[0, 1, 2]),
            ("af", "be", &[]),
            ("ab", "abc", &[]),
            ("abc", "bca", &[0]),
        ];
        for (text, p, want) in cases {
            assert_eq!(
                Solution::find_anagrams(s(text), s(p)),
                want,
                "{text:?} {p:?}"
            );
        }
    }

    #[test]
    fn character_replacement() {
        for (text, k, want) in [
            ("ABAB", 2, 4),
            ("AABABBA", 1, 4),
            ("AAAA", 0, 4),
            ("ABCD", 0, 1),
            ("A", 1, 1),
            ("ABCD", 4, 4),
        ] {
            assert_eq!(
                Solution::character_replacement(s(text), k),
                want,
                "{text:?} k={k}"
            );
        }
    }

    #[test]
    fn contains_nearby_duplicate() {
        let cases: [(&[i32], i32, bool); 8] = [
            (&[1, 2, 3, 1], 3, true),
            (&[1, 0, 1, 1], 1, true),
            (&[1, 2, 3, 1, 2, 3], 2, false),
            (&[], 1, false),
            (&[1], 0, false),
            (&[1, 1], 0, false),
            (&[1, 2, 1], 2, true),
            (&[1, 2, 3, 1], 2, false),
        ];
        for (nums, k, want) in cases {
            assert_eq!(
                Solution::contains_nearby_duplicate(nums.to_vec(), k),
                want,
                "{nums:?} k={k}"
            );
        }
    }

    fn access(entries: &[(&str, &str)]) -> Vec<Vec<String>> {
        entries
            .iter()
            .map(|&(name, time)| vec![s(name), s(time)])
            .collect()
    }

    fn sorted<T: Ord>(mut v: Vec<T>) -> Vec<T> {
        v.sort();
        v
    }

    #[test]
    fn find_high_access_employees() {
        type Case = (
            &'static [(&'static str, &'static str)],
            &'static [&'static str],
        );
        let cases: [Case; 6] = [
            (
                &[
                    ("a", "0549"),
                    ("b", "0457"),
                    ("a", "0532"),
                    ("a", "0621"),
                    ("b", "0540"),
                ],
                &["a"],
            ),
            (&[("a", "0800"), ("a", "1400"), ("a", "2000")], &[]),
            // exactly an hour apart is not within the hour
            (&[("a", "0100"), ("a", "0159"), ("a", "0200")], &[]),
            (&[("a", "0100"), ("a", "0159"), ("a", "0159")], &["a"]),
            (
                &[
                    ("a", "0100"),
                    ("a", "0110"),
                    ("a", "0120"),
                    ("b", "0200"),
                    ("b", "0210"),
                    ("b", "0220"),
                ],
                &["a", "b"],
            ),
            (&[("a", "0100"), ("a", "0110")], &[]),
        ];
        for (entries, want) in cases {
            assert_eq!(
                sorted(Solution::find_high_access_employees(access(entries))),
                want,
                "{entries:?}"
            );
        }
    }

    #[test]
    fn longest_ones() {
        let cases: [(&[i32], i32, i32); 6] = [
            (&[1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0], 2, 6),
            (
                &[0, 0, 1, 1, 0, 0, 1, 1, 1, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1],
                3,
                10,
            ),
            (&[1, 1, 1, 1], 0, 4),
            (&[1, 0, 1, 1, 0], 0, 2),
            (&[0, 1, 0, 1, 0], 3, 5),
            (&[0], 1, 1),
        ];
        for (nums, k, want) in cases {
            assert_eq!(
                Solution::longest_ones(nums.to_vec(), k),
                want,
                "{nums:?} k={k}"
            );
        }
    }

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn string_upto(&mut self, bound: u64, alphabet: &str) -> String {
            let n = self.below(bound) as usize;
            self.string(n, alphabet)
        }

        fn string_between(&mut self, lo: i32, hi: i32, alphabet: &str) -> String {
            let n = self.between(lo, hi) as usize;
            self.string(n, alphabet)
        }

        fn ints_upto(&mut self, bound: u64, lo: i32, hi: i32) -> Vec<i32> {
            let n = self.below(bound) as usize;
            self.ints(n, lo, hi)
        }

        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        fn between(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.below((hi - lo + 1) as u64) as i32
        }

        fn string(&mut self, n: usize, alphabet: &str) -> String {
            let alphabet = alphabet.as_bytes();
            (0..n)
                .map(|_| alphabet[self.below(alphabet.len() as u64) as usize] as char)
                .collect()
        }

        fn ints(&mut self, n: usize, lo: i32, hi: i32) -> Vec<i32> {
            (0..n).map(|_| self.between(lo, hi)).collect()
        }
    }

    /// Scans forward from every start until a repeat.
    fn longest_unique_brute(text: &str) -> i32 {
        let bytes = text.as_bytes();
        (0..bytes.len())
            .map(|i| {
                let mut seen = HashSet::new();
                bytes[i..].iter().take_while(|&&c| seen.insert(c)).count()
            })
            .max()
            .unwrap_or(0) as i32
    }

    fn counts(text: &str) -> HashMap<u8, i32> {
        let mut counts = HashMap::new();
        for &c in text.as_bytes() {
            *counts.entry(c).or_insert(0) += 1;
        }
        counts
    }

    fn covers(window: &str, t: &str) -> bool {
        let have = counts(window);
        counts(t)
            .iter()
            .all(|(c, n)| have.get(c).copied().unwrap_or(0) >= *n)
    }

    /// Binary-searches the shortest length L such that some fixed window of
    /// length L covers t; 0 if none does.
    fn min_window_len_by_length(text: &str, t: &str) -> usize {
        let (bytes, need) = (text.as_bytes(), counts(t));
        let covers_at = |length: usize| {
            let mut have: HashMap<u8, i32> = HashMap::new();
            let mut missing = t.len() as i32;
            for i in 0..bytes.len() {
                let entry = have.entry(bytes[i]).or_insert(0);
                *entry += 1;
                if *entry <= need.get(&bytes[i]).copied().unwrap_or(0) {
                    missing -= 1;
                }
                if i >= length {
                    let old = bytes[i - length];
                    let entry = have.get_mut(&old).expect("in the window");
                    if *entry <= need.get(&old).copied().unwrap_or(0) {
                        missing += 1;
                    }
                    *entry -= 1;
                }
                if i + 1 >= length && missing == 0 {
                    return true;
                }
            }
            false
        };
        if !covers_at(bytes.len()) {
            return 0;
        }
        (1..=bytes.len())
            .collect::<Vec<_>>()
            .partition_point(|&length| !covers_at(length))
            + 1
    }

    /// Tries each letter as the one kept: the longest window with at most k others.
    fn character_replacement_by_letter(text: &str, k: i32) -> i32 {
        let bytes = text.as_bytes();
        let mut best = 0;
        for keep in b'A'..=b'Z' {
            let (mut others, mut left) = (0, 0);
            for right in 0..bytes.len() {
                others += i32::from(bytes[right] != keep);
                while others > k {
                    others -= i32::from(bytes[left] != keep);
                    left += 1;
                }
                best = best.max(right + 1 - left);
            }
        }
        best as i32
    }

    /// Slides a window exactly as long as p and compares 26 counts.
    fn find_anagrams_fixed(text: &str, p: &str) -> Vec<i32> {
        let (bytes, mut want, mut have, mut starts) = (text.as_bytes(), [0; 26], [0; 26], vec![]);
        for &c in p.as_bytes() {
            want[(c - b'a') as usize] += 1;
        }
        for i in 0..bytes.len() {
            have[(bytes[i] - b'a') as usize] += 1;
            if i >= p.len() {
                have[(bytes[i - p.len()] - b'a') as usize] -= 1;
            }
            if i + 1 >= p.len() && have == want {
                starts.push((i + 1 - p.len()) as i32);
            }
        }
        starts
    }

    /// Binary-searches prefix sums for each start.
    fn min_sub_array_len_binary_search(target: i32, nums: &[i32]) -> i32 {
        let mut prefix = vec![0i64];
        for &num in nums {
            prefix.push(prefix[prefix.len() - 1] + i64::from(num));
        }
        let mut best = 0;
        for i in 0..nums.len() {
            let j = prefix.partition_point(|&p| p < prefix[i] + i64::from(target));
            if j <= nums.len() && (best == 0 || j - i < best) {
                best = j - i;
            }
        }
        best as i32
    }

    /// Converts to minutes and tries every three accesses.
    fn high_access_brute(access_times: &[Vec<String>]) -> Vec<String> {
        let mut minutes: HashMap<&str, Vec<i32>> = HashMap::new();
        for entry in access_times {
            let (h, m): (i32, i32) = (
                entry[1][..2].parse().unwrap(),
                entry[1][2..].parse().unwrap(),
            );
            minutes.entry(&entry[0]).or_default().push(h * 60 + m);
        }
        let mut names = vec![];
        for (name, ts) in minutes {
            let n = ts.len();
            let found = (0..n).any(|a| {
                (0..n).any(|b| {
                    (0..n).any(|c| {
                        a != b
                            && b != c
                            && a != c
                            && (ts[a]..ts[a] + 60).contains(&ts[b])
                            && (ts[a]..ts[a] + 60).contains(&ts[c])
                    })
                })
            });
            if found {
                names.push(name.to_string());
            }
        }
        sorted(names)
    }

    /// Counts zeros with prefix sums and binary-searches the furthest left
    /// each right can reach.
    fn longest_ones_binary_search(nums: &[i32], k: i32) -> i32 {
        let mut zeros = vec![0];
        for &num in nums {
            zeros.push(zeros[zeros.len() - 1] + 1 - num);
        }
        (1..=nums.len())
            .map(|right| right - zeros[..right].partition_point(|&z| z < zeros[right] - k))
            .max()
            .unwrap_or(0) as i32
    }

    #[test]
    fn matches_brute() {
        let mut rng = Rng(3);
        for _ in 0..1000 {
            let text = rng.string_upto(16, "abcd");
            let k = rng.between(0, 3);
            assert_eq!(
                Solution::length_of_longest_substring(text.clone()),
                longest_unique_brute(&text),
                "3 {text:?}"
            );
            let wide: String = text
                .chars()
                .map(|c| ['α', 'β', 'γ', 'δ'][(c as u8 - b'a') as usize])
                .collect();
            assert_eq!(
                Solution::length_of_longest_substring_rune(wide.clone()),
                longest_unique_brute(&text),
                "3 rune {wide:?}"
            );

            // 76: the answer is unique on LeetCode; here ties can occur, so
            // check the length and that the window covers t
            let t = rng.string_between(1, 4, "abcd");
            let got = Solution::min_window(text.clone(), t.clone());
            assert_eq!(
                got.len(),
                min_window_len_by_length(&text, &t),
                "76 {text:?} {t:?}"
            );
            assert!(
                got.is_empty() || (text.contains(&got) && covers(&got, &t)),
                "76 {text:?} {t:?} -> {got:?}"
            );

            let upper = rng.string_upto(16, "ABC");
            assert_eq!(
                Solution::character_replacement(upper.clone(), k),
                character_replacement_by_letter(&upper, k),
                "424 {upper:?} k={k}"
            );

            let (p, hay) = (rng.string_between(1, 4, "abc"), rng.string_upto(16, "abc"));
            assert_eq!(
                Solution::find_anagrams(hay.clone(), p.clone()),
                find_anagrams_fixed(&hay, &p),
                "438 {hay:?} {p:?}"
            );

            let (nums, goal) = (rng.ints_upto(12, 1, 5), rng.between(1, 20));
            assert_eq!(
                Solution::min_sub_array_len(goal, nums.clone()),
                min_sub_array_len_binary_search(goal, &nums),
                "209 {nums:?} {goal}"
            );

            let entries: Vec<Vec<String>> = (0..rng.below(10))
                .map(|_| {
                    vec![
                        rng.string(1, "xyz"),
                        format!("{:02}{:02}", rng.below(3), rng.below(60)),
                    ]
                })
                .collect();
            assert_eq!(
                sorted(Solution::find_high_access_employees(entries.clone())),
                high_access_brute(&entries),
                "2933 {entries:?}"
            );

            let (dup, gap) = (rng.ints_upto(10, 0, 4), rng.between(0, 4));
            let nearby = (0..dup.len())
                .any(|i| (i + 1..dup.len().min(i + gap as usize + 1)).any(|j| dup[i] == dup[j]));
            assert_eq!(
                Solution::contains_nearby_duplicate(dup.clone(), gap),
                nearby,
                "219 {dup:?} {gap}"
            );

            let bits = rng.ints_upto(16, 0, 1);
            assert_eq!(
                Solution::longest_ones(bits.clone(), k),
                longest_ones_binary_search(&bits, k),
                "1004 {bits:?} k={k}"
            );
        }
    }

    // LeetCode's limits: 3 has n <= 5*10^4; 76, 424, 209, 219 and 1004 have
    // n <= 10^5; 438 has n <= 3*10^4; 2933 has at most 100 accesses.

    #[test]
    fn largest_inputs() {
        let mut rng = Rng(4);
        let printable: String = (b' '..=b'~').map(char::from).collect();
        let letters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

        let text = rng.string(50_000, &printable);
        assert_eq!(
            Solution::length_of_longest_substring(text.clone()),
            longest_unique_brute(&text)
        );
        assert_eq!(
            Solution::length_of_longest_substring(printable.repeat(600)[..50_000].to_string()),
            95
        );

        let (text, t) = (rng.string(100_000, letters), rng.string(200, letters));
        assert_eq!(
            Solution::min_window(text.clone(), t.clone()).len(),
            min_window_len_by_length(&text, &t)
        );
        let long = format!(
            "{}x{}y{}",
            "a".repeat(50_000),
            "a".repeat(10),
            "a".repeat(49_988)
        );
        assert_eq!(
            Solution::min_window(long, s("xaay")),
            format!("x{}y", "a".repeat(10))
        );

        let text = rng.string(100_000, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
        for k in [0, 7, 5000] {
            assert_eq!(
                Solution::character_replacement(text.clone(), k),
                character_replacement_by_letter(&text, k),
                "424 k={k}"
            );
        }

        let text = rng.string(30_000, "ab");
        assert_eq!(
            Solution::find_anagrams(text.clone(), s("aabab")),
            find_anagrams_fixed(&text, "aabab")
        );

        let nums = rng.ints(100_000, 1, 10_000);
        for target in [1, 77_777, 1_000_000_000] {
            assert_eq!(
                Solution::min_sub_array_len(target, nums.clone()),
                min_sub_array_len_binary_search(target, &nums),
                "209 {target}"
            );
        }

        let entries: Vec<Vec<String>> = (0..100)
            .map(|_| {
                vec![
                    rng.string(1, "abcde"),
                    format!("{:02}{:02}", rng.below(24), rng.below(60)),
                ]
            })
            .collect();
        assert_eq!(
            sorted(Solution::find_high_access_employees(entries.clone())),
            high_access_brute(&entries)
        );

        // all distinct except one pair 777 apart
        let mut nums: Vec<i32> = (0..100_000).collect();
        for i in (1..nums.len()).rev() {
            nums.swap(i, rng.below(i as u64 + 1) as usize);
        }
        nums[90_000] = nums[90_000 - 777];
        assert!(Solution::contains_nearby_duplicate(nums.clone(), 777));
        assert!(!Solution::contains_nearby_duplicate(nums, 776));

        let bits = rng.ints(100_000, 0, 1);
        for k in [0, 10, 50_000] {
            assert_eq!(
                Solution::longest_ones(bits.clone(), k),
                longest_ones_binary_search(&bits, k),
                "1004 k={k}"
            );
        }
    }
}
