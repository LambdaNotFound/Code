//! LeetCode string problems: string to integer (atoi), add binary, longest
//! palindrome, group anagrams, valid palindrome I, II and III, longest
//! common prefix, largest number, remove all adjacent duplicates in string,
//! roman to integer, string compression, add strings

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 8. String to Integer (atoi)
     *
     * Convert s to a 32-bit signed integer the way C's atoi does: skip
     * leading spaces, read an optional sign, then read digits up to the first
     * non-digit, clamping the result to [-2^31, 2^31 - 1].
     *
     * One pass in that order. The clamp is checked after every digit, so the
     * value never grows far past 2^31 and an i64 holds it.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/string/string.go
     */
    pub fn my_atoi(s: String) -> i32 {
        let s = s.trim_start_matches(' ').as_bytes(); // only leading spaces
        let (sign, digits) = match s.first() {
            Some(b'-') => (-1i64, &s[1..]),
            Some(b'+') => (1, &s[1..]),
            _ => (1, s),
        };

        let mut res: i64 = 0;
        for &c in digits.iter().take_while(|c| c.is_ascii_digit()) {
            res = res * 10 + (c - b'0') as i64;
            if sign * res > i32::MAX as i64 {
                return i32::MAX;
            }
            if sign * res < i32::MIN as i64 {
                return i32::MIN;
            }
        }
        (sign * res) as i32
    }

    /**
     * 67. Add Binary
     *
     * Return the sum of two binary strings as a binary string.
     *
     * Add from the last digit of each, as by hand: digit + digit + carry
     * gives the result digit (sum % 2) and the next carry (sum / 2). Digits
     * are written least significant first, then reversed once.
     *
     * Time: O(m + n)
     * Space: O(m + n)
     * translated from go/dsa/string/string.go
     */
    pub fn add_binary(a: String, b: String) -> String {
        let (a, b) = (a.as_bytes(), b.as_bytes());
        let (mut i, mut j) = (a.len(), b.len()); // one past the next digit
        let mut out: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
        let mut carry = 0;
        while i > 0 || j > 0 || carry > 0 {
            let mut sum = carry;
            if i > 0 {
                i -= 1;
                sum += a[i] - b'0';
            }
            if j > 0 {
                j -= 1;
                sum += b[j] - b'0';
            }
            out.push(b'0' + sum % 2);
            carry = sum / 2;
        }
        out.reverse();
        String::from_utf8(out).unwrap()
    }

    /**
     * 409. Longest Palindrome
     *
     * Given a string s which consists of lowercase or uppercase letters,
     * return the length of the longest palindrome that can be built with
     * those letters.
     *
     * A palindrome uses letters in pairs, one on each side, plus at most one
     * unpaired letter in the middle. So take the even part of every count,
     * and add 1 if any count is odd.
     *
     * Time: O(n)
     * Space: O(1), a count per ASCII byte
     * translated from go/dsa/string/string.go
     */
    pub fn longest_palindrome(s: String) -> i32 {
        let mut freq = [0; 128];
        for c in s.bytes() {
            freq[c as usize] += 1;
        }

        let (mut res, mut has_odd) = (0, false);
        for v in freq {
            res += v - v % 2; // take even part: v if even, v-1 if odd
            has_odd |= v % 2 == 1; // at least one odd freq char exists
        }
        // place one odd char in the center
        res + has_odd as i32
    }

    // longest_palindrome_alt pairs letters as they arrive: a letter's second
    // copy completes a pair worth 2 and clears its flag, so the letters still
    // flagged at the end are unpaired, and one of them can sit in the middle.
    // Time: O(n)
    // Space: O(1)
    pub fn longest_palindrome_alt(s: String) -> i32 {
        let mut res = 0;
        let mut unpaired = [false; 128];
        for c in s.bytes() {
            let flag = &mut unpaired[c as usize];
            if *flag {
                res += 2;
            }
            *flag = !*flag;
        }
        res + unpaired.contains(&true) as i32
    }

    /**
     * 49. Group Anagrams
     *
     * Group the strings that are anagrams of each other.
     *
     * Anagrams sort to the same string, so the sorted string keys the group.
     *
     * Time: O(n·k log k) for n strings of length up to k
     * Space: O(n·k)
     * translated from go/dsa/string/string.go
     */
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut anagrams: HashMap<Vec<u8>, Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = s.as_bytes().to_vec();
            key.sort_unstable();
            anagrams.entry(key).or_default().push(s);
        }
        anagrams.into_values().collect()
    }

    /**
     * 125. Valid Palindrome
     *
     * Return whether s reads the same both ways once lowercased and stripped
     * of everything but letters and digits.
     *
     * Build that cleaned string, then compare it from both ends inward.
     * LeetCode's s is printable ASCII, so this works on bytes.
     *
     * Time: O(n)
     * Space: O(n) for the cleaned copy
     * translated from go/dsa/string/string.go
     */
    pub fn is_palindrome(s: String) -> bool {
        let cleaned: Vec<u8> = s
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        cleaned.iter().eq(cleaned.iter().rev())
    }

    // is_palindrome_two_pointers skips the copy: a pointer from each end
    // steps over anything that isn't a letter or digit, and the two
    // characters it stops on must match, ignoring case.
    // Time: O(n)
    // Space: O(1)
    pub fn is_palindrome_two_pointers(s: String) -> bool {
        let s = s.as_bytes();
        let (mut left, mut right) = (0, s.len().saturating_sub(1));
        while left < right {
            if s[left].is_ascii_alphanumeric() && s[right].is_ascii_alphanumeric() {
                if !s[left].eq_ignore_ascii_case(&s[right]) {
                    return false;
                }
                left += 1;
                right -= 1;
            } else if !s[left].is_ascii_alphanumeric() {
                left += 1;
            } else {
                right -= 1;
            }
        }
        true
    }

    /**
     * 680. Valid Palindrome II
     *
     * Given a string s, return true if the s can be palindrome after
     * deleting at most one character from it.
     *
     * Match from both ends. The pairs before the first mismatch match
     * whatever is deleted, and at the mismatch one of the two characters has
     * to go: s is valid if s[l+1..r] or s[l..r-1] is a palindrome.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/string/string.go
     */
    pub fn valid_palindrome(s: String) -> bool {
        fn is_valid(t: &[u8]) -> bool {
            t.iter().eq(t.iter().rev())
        }

        let s = s.as_bytes();
        let (mut i, mut j) = (0, s.len() - 1);
        while i < j {
            if s[i] != s[j] {
                return is_valid(&s[i + 1..=j]) || is_valid(&s[i..j]);
            }
            i += 1;
            j -= 1;
        }
        true
    }

    /**
     * 1216. Valid Palindrome III
     *
     * Return whether s can become a palindrome by deleting at most k
     * characters.
     *
     * dp[l][r] is the fewest deletions that make s[l..r] a palindrome. Equal
     * ends cost what the inside costs, dp[l+1][r-1]; otherwise one end goes,
     * 1 + min(dp[l+1][r], dp[l][r-1]). Filling l from the right needs only
     * row l+1 (prev) and row l (cur). Entries left of the diagonal are never
     * written and stay 0, the cost of an empty or one-letter string.
     *
     * Time: O(n²)
     * Space: O(n)
     * translated from go/dsa/string/string.go
     */
    pub fn is_valid_palindrome(s: String, k: i32) -> bool {
        let s = s.as_bytes();
        let n = s.len();
        let (mut prev, mut cur) = (vec![0; n], vec![0; n]); // rows l+1 and l
        for l in (0..n.saturating_sub(1)).rev() {
            for r in l + 1..n {
                cur[r] = if s[l] == s[r] {
                    prev[r - 1]
                } else {
                    1 + prev[r].min(cur[r - 1])
                };
            }
            std::mem::swap(&mut prev, &mut cur);
        }
        prev[n - 1] <= k
    }

    /**
     * 14. Longest Common Prefix
     *
     * Return the longest prefix shared by every string in strs.
     *
     * Vertical scan: compare each position of strs[0] with the same position
     * of every other string. The first mismatch, or the end of any string,
     * ends the prefix.
     *
     * Time: O(S), S the total length of the strings
     * Space: O(1)
     * translated from go/dsa/string/string.go
     */
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let first = strs[0].as_bytes();
        for (pos, &ch) in first.iter().enumerate() {
            for other in &strs[1..] {
                if other.as_bytes().get(pos) != Some(&ch) {
                    return strs[0][..pos].to_string();
                }
            }
        }
        strs[0].clone()
    }

    /**
     * 179. Largest Number
     *
     * Arrange non-negative integers so that their concatenation is the
     * largest number, and return it as a string.
     *
     * Sort the numbers as strings, a before b when a+b > b+a. That order is
     * transitive, and in it no swap of neighbours makes the concatenation
     * larger. If the first is "0", all are zero, and the answer is "0", not
     * "00...".
     *
     * Time: O(n log n · L), L the most digits in a number
     * Space: O(n·L)
     * translated from go/dsa/string/string.go
     */
    pub fn largest_number(nums: Vec<i32>) -> String {
        let mut strs: Vec<String> = nums.iter().map(|num| num.to_string()).collect();
        strs.sort_by(|a, b| (b.clone() + a).cmp(&(a.clone() + b)));

        // edge case: all zeros
        if strs[0] == "0" {
            return "0".to_string();
        }
        strs.concat()
    }

    /**
     * 1047. Remove All Adjacent Duplicates In String
     *
     * Repeatedly remove two adjacent equal letters until none are left, and
     * return the result.
     *
     * Keep the letters that survive so far on a stack. A letter equal to the
     * top cancels it; any other letter is pushed. Removing a pair lets its
     * neighbours meet, as the new top then meets the next letter.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/string/string.go
     */
    pub fn remove_duplicates(s: String) -> String {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());
        for c in s.bytes() {
            if stack.last() == Some(&c) {
                stack.pop();
            } else {
                stack.push(c);
            }
        }
        String::from_utf8(stack).unwrap()
    }

    /**
     * 13. Roman to Integer
     *
     * Convert a Roman numeral to an integer.
     *
     * Add each symbol's value, except that a symbol smaller than the one
     * after it is subtracted, as the I in IV and the C in CM are.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/string/string.go
     */
    pub fn roman_to_int(s: String) -> i32 {
        fn to_int(c: u8) -> i32 {
            match c {
                b'I' => 1,
                b'V' => 5,
                b'X' => 10,
                b'L' => 50,
                b'C' => 100,
                b'D' => 500,
                _ => 1000, // 'M'
            }
        }

        let s = s.as_bytes();
        let mut res = 0;
        for i in 0..s.len() {
            if i + 1 < s.len() && to_int(s[i]) < to_int(s[i + 1]) {
                res -= to_int(s[i]);
            } else {
                res += to_int(s[i]);
            }
        }
        res
    }

    /**
     * 443. String Compression
     *
     * Compress chars in place: each run of a repeated character becomes the
     * character, followed by the run's length if it is more than 1. Return
     * the new length.
     *
     * Input: chars = ["a","a","b","b","c","c","c"]
     * Output: 6, chars = ["a","2","b","2","c","3"]
     *
     * Input: chars = ["a","b","b","b","b","b","b","b","b","b","b","b","b"]
     * Output: 4, chars = ["a","b","1","2"]
     *
     * right scans to the end of each run and left writes its compressed form.
     * A run of c characters writes 1 + (digits of c, if c > 1) <= c of them,
     * so left never passes right.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/string/string.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn compress(chars: &mut Vec<char>) -> i32 {
        let (mut left, mut right) = (0, 0);
        while right < chars.len() {
            let ch = chars[right];
            let mut count = 0;
            while right < chars.len() && chars[right] == ch {
                right += 1;
                count += 1;
            }

            chars[left] = ch;
            left += 1;
            if count > 1 {
                for digit in count.to_string().chars() {
                    chars[left] = digit;
                    left += 1;
                }
            }
        }
        left as i32
    }

    /**
     * 415. Add Strings
     *
     * Return the sum of two non-negative integers given as decimal strings,
     * without converting them to integers.
     *
     * Add from the last digit of each, as by hand: digit + digit + carry
     * gives the result digit (sum % 10) and the next carry (sum / 10). Digits
     * are written least significant first, then reversed once.
     *
     * Time: O(m + n)
     * Space: O(m + n)
     * translated from go/dsa/string/string.go
     */
    pub fn add_strings(num1: String, num2: String) -> String {
        let (a, b) = (num1.as_bytes(), num2.as_bytes());
        let (mut m, mut n) = (a.len(), b.len()); // one past the next digit
        let mut out: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
        let mut carry = 0;
        while m > 0 || n > 0 || carry > 0 {
            let mut sum = carry;
            if m > 0 {
                m -= 1;
                sum += a[m] - b'0';
            }
            if n > 0 {
                n -= 1;
                sum += b[n] - b'0';
            }
            carry = sum / 10;
            out.push(b'0' + sum % 10);
        }
        out.reverse();
        String::from_utf8(out).unwrap()
    }
}

/**
 * Tests: Go's cases from go/dsa/string/string_test.go, checks against brute
 * force or u128 arithmetic, and LeetCode's largest inputs. Rng is shared
 * with text_justification.rs.
 */
#[cfg(test)]
pub(crate) mod tests {
    use super::Solution;

    fn s(text: &str) -> String {
        text.to_string()
    }

    /// xorshift; the crate has no rand
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        pub(crate) fn between(&mut self, lo: usize, hi: usize) -> usize {
            lo + self.below((hi - lo + 1) as u64) as usize
        }

        /// a string of lo..=hi bytes drawn from alphabet
        pub(crate) fn string(&mut self, lo: usize, hi: usize, alphabet: &str) -> String {
            let n = self.between(lo, hi);
            let alphabet = alphabet.as_bytes();
            (0..n)
                .map(|_| alphabet[self.below(alphabet.len() as u64) as usize] as char)
                .collect()
        }
    }

    /// Groups and the strings in them come in any order; sort both.
    fn normalize(groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        let mut groups: Vec<Vec<String>> = groups
            .into_iter()
            .map(|mut g| {
                g.sort();
                g
            })
            .collect();
        groups.sort();
        groups
    }

    fn owned(groups: &[&[&str]]) -> Vec<Vec<String>> {
        groups
            .iter()
            .map(|g| g.iter().map(|s| s.to_string()).collect())
            .collect()
    }

    type Groups = &'static [&'static [&'static str]];

    #[test]
    fn group_anagrams() {
        // same cases as Test_groupAnagrams in go/dsa/string/string_test.go,
        // then extra edge cases
        let cases: &[(&str, &[&str], Groups)] = &[
            (
                "leetcode_1",
                &["eat", "tea", "tan", "ate", "nat", "bat"],
                &[&["bat"], &["nat", "tan"], &["ate", "eat", "tea"]],
            ),
            ("single_empty", &[""], &[&[""]]),
            ("single_char", &["a"], &[&["a"]]),
            ("all_same", &["ab", "ba", "ab"], &[&["ab", "ab", "ba"]]),
            ("two_empty", &["", ""], &[&["", ""]]),
            (
                "rotations",
                &["abc", "bca", "cab", "d"],
                &[&["abc", "bca", "cab"], &["d"]],
            ),
            ("different_counts", &["aab", "abb"], &[&["aab"], &["abb"]]),
            (
                "same_char_sum",
                &["bdddddddddd", "bbbbbbbbbbc"],
                &[&["bdddddddddd"], &["bbbbbbbbbbc"]],
            ),
        ];
        for &(name, strs, want) in cases {
            let strs = strs.iter().map(|s| s.to_string()).collect();
            assert_eq!(
                normalize(Solution::group_anagrams(strs)),
                normalize(owned(want)),
                "case {name}"
            );
        }
    }

    #[test]
    fn my_atoi() {
        let cases = [
            ("42", 42),
            (" -042", -42),
            ("1337c0d3", 1337),
            ("0-1", 0),
            ("words and 987", 0),
            ("+100", 100),
            ("", 0),
            ("   ", 0),
            ("9999999999", i32::MAX),
            ("-9999999999", i32::MIN),
            ("2147483647", i32::MAX),
            ("-2147483648", i32::MIN),
            ("2147483648", i32::MAX),
            ("-2147483649", i32::MIN),
            ("007", 7),
            ("42abc", 42),
            ("1 2", 1), // a space after the start ends the number
            ("- 1", 0),
            ("  +0 123", 0),
            ("+-12", 0),
            ("3.14159", 3),
        ];
        for (text, want) in cases {
            assert_eq!(Solution::my_atoi(s(text)), want, "{text:?}");
        }
    }

    #[test]
    fn add_binary() {
        let cases = [
            ("11", "1", "100"),
            ("1010", "1011", "10101"),
            ("0", "0", "0"),
            ("1", "0", "1"),
            ("111", "1", "1000"),
            ("1", "111", "1000"),
            ("11", "11", "110"),
        ];
        for (a, b, want) in cases {
            assert_eq!(Solution::add_binary(s(a), s(b)), want, "{a} + {b}");
        }
    }

    type Palindrome = fn(String) -> i32;
    const LONGEST: [(&str, Palindrome); 2] = [
        ("counts", Solution::longest_palindrome),
        ("alt", Solution::longest_palindrome_alt),
    ];

    #[test]
    fn longest_palindrome() {
        let cases = [
            ("abccccdd", 7),
            ("a", 1),
            ("aaaa", 4),
            ("ab", 1),
            ("Aa", 1),
            ("aaabbbc", 5),
            ("abc", 1),
            ("aabbcc", 6),
        ];
        for (text, want) in cases {
            for (name, f) in LONGEST {
                assert_eq!(f(s(text)), want, "{name} {text:?}");
            }
        }
    }

    #[test]
    fn is_palindrome() {
        let cases = [
            ("A man, a plan, a canal: Panama", true),
            ("race a car", false),
            (" ", true),
            ("a", true),
            ("   ", true),
            ("12321", true),
            ("0P", false),
            ("AbBa", true),
        ];
        for (text, want) in cases {
            assert_eq!(Solution::is_palindrome(s(text)), want, "{text:?}");
            assert_eq!(
                Solution::is_palindrome_two_pointers(s(text)),
                want,
                "{text:?}"
            );
        }
    }

    #[test]
    fn valid_palindrome() {
        let cases = [
            ("aba", true),
            ("abca", true),
            ("abc", false),
            ("a", true),
            ("racecar", true),
            ("abcbba", true),
            ("xabcba", true),
            ("abcbxa", true),
            ("abcxyba", false),
        ];
        for (text, want) in cases {
            assert_eq!(Solution::valid_palindrome(s(text)), want, "{text:?}");
        }
    }

    #[test]
    fn is_valid_palindrome() {
        let cases = [
            ("abcdeca", 2, true),
            ("abbababa", 1, true),
            ("abca", 1, true),
            ("abcd", 1, false),
            ("abcda", 2, true),
            ("xyz", 3, true),
            ("xyz", 1, false),
            ("aba", 1, true),
            ("a", 1, true),
            ("ab", 1, true),
            ("abcddcba", 1, true),
            ("abcdefgh", 2, false),
        ];
        for (text, k, want) in cases {
            assert_eq!(
                Solution::is_valid_palindrome(s(text), k),
                want,
                "{text:?} k={k}"
            );
        }
    }

    #[test]
    fn longest_common_prefix() {
        let cases: &[(&[&str], &str)] = &[
            (&["flower", "flow", "flight"], "fl"),
            (&["dog", "racecar", "car"], ""),
            (&["abc", "abc", "abc"], "abc"),
            (&["hello"], "hello"),
            (&["a", "b"], ""),
            (&["", "abc"], ""),
            (&["abc", "ab"], "ab"),
        ];
        for &(strs, want) in cases {
            let owned = strs.iter().map(|x| s(x)).collect();
            assert_eq!(Solution::longest_common_prefix(owned), want, "{strs:?}");
        }
    }

    #[test]
    fn largest_number() {
        let cases: &[(&[i32], &str)] = &[
            (&[10, 2], "210"),
            (&[3, 30, 34, 5, 9], "9534330"),
            (&[0, 0], "0"),
            (&[1], "1"),
            (&[1, 1, 1], "111"),
            (&[121, 12], "12121"),
        ];
        for &(nums, want) in cases {
            assert_eq!(Solution::largest_number(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn remove_duplicates() {
        let cases = [
            ("abbaca", "ca"),
            ("abc", "abc"),
            ("aabbcc", ""),
            ("aabaa", "b"),
            ("a", "a"),
            ("azxxzy", "ay"),
            ("aaa", "a"),
        ];
        for (text, want) in cases {
            assert_eq!(Solution::remove_duplicates(s(text)), want, "{text:?}");
        }
    }

    #[test]
    fn roman_to_int() {
        let cases = [
            ("III", 3),
            ("LVIII", 58),
            ("MCMXCIV", 1994),
            ("IV", 4),
            ("IX", 9),
            ("XL", 40),
            ("XC", 90),
            ("CD", 400),
            ("CM", 900),
            ("M", 1000),
        ];
        for (text, want) in cases {
            assert_eq!(Solution::roman_to_int(s(text)), want, "{text:?}");
        }
    }

    #[test]
    fn compress() {
        let cases = [
            ("aabbccc", "a2b2c3"),
            ("a", "a"),
            ("abbbbbbbbbbbb", "ab12"),
            ("abc", "abc"),
            ("xx", "x2"),
        ];
        for (text, want) in cases {
            let mut chars: Vec<char> = text.chars().collect();
            let n = Solution::compress(&mut chars) as usize;
            assert_eq!(chars[..n].iter().collect::<String>(), want, "{text:?}");
        }
    }

    #[test]
    fn add_strings() {
        let cases = [
            ("11", "123", "134"),
            ("456", "77", "533"),
            ("999", "1", "1000"),
            ("0", "0", "0"),
            ("1", "9999", "10000"),
            ("3", "4", "7"),
        ];
        for (a, b, want) in cases {
            assert_eq!(Solution::add_strings(s(a), s(b)), want, "{a} + {b}");
        }
    }

    // ---- brute-force oracles ----

    /// LeetCode's steps one at a time, parsing at most 12 digits (past
    /// leading zeros) into an i128, so it needs no early clamp
    fn atoi_by_rules(text: &str) -> i32 {
        let t = text.trim_start_matches(' ');
        let (sign, rest) = match t.as_bytes().first() {
            Some(b'-') => (-1i128, &t[1..]),
            Some(b'+') => (1, &t[1..]),
            _ => (1, t),
        };
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let digits = digits.trim_start_matches('0');
        if digits.is_empty() {
            return 0;
        }
        if digits.len() > 12 {
            return if sign > 0 { i32::MAX } else { i32::MIN };
        }
        let v = sign * digits.parse::<i128>().unwrap();
        v.clamp(i32::MIN as i128, i32::MAX as i128) as i32
    }

    fn int_to_roman(mut n: i32) -> String {
        let table = [
            (1000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ];
        let mut out = String::new();
        for (value, symbol) in table {
            while n >= value {
                out += symbol;
                n -= value;
            }
        }
        out
    }

    fn is_pal(t: &[u8]) -> bool {
        t.iter().eq(t.iter().rev())
    }

    /// tries every subset of positions to delete
    fn min_deletions_brute(text: &str) -> i32 {
        let b = text.as_bytes();
        (0u32..1 << b.len())
            .filter(|&mask| {
                let kept: Vec<u8> = (0..b.len())
                    .filter(|&i| mask >> i & 1 == 0)
                    .map(|i| b[i])
                    .collect();
                is_pal(&kept)
            })
            .map(u32::count_ones)
            .min()
            .unwrap() as i32
    }

    /// the letters kept form the longest palindromic subsequence, the
    /// longest common subsequence of s and its reverse
    fn min_deletions_by_lcs(text: &str) -> i32 {
        let a = text.as_bytes();
        let rev: Vec<u8> = a.iter().rev().copied().collect();
        let n = a.len();
        let mut prev = vec![0; n + 1];
        for i in 1..=n {
            let mut cur = vec![0; n + 1];
            for j in 1..=n {
                cur[j] = if a[i - 1] == rev[j - 1] {
                    prev[j - 1] + 1
                } else {
                    prev[j].max(cur[j - 1])
                };
            }
            prev = cur;
        }
        (n - prev[n]) as i32
    }

    /// every order of strs, by swapping into place
    fn permutations(strs: &mut [String], k: usize, visit: &mut dyn FnMut(&[String])) {
        if k == strs.len() {
            visit(strs);
            return;
        }
        for i in k..strs.len() {
            strs.swap(k, i);
            permutations(strs, k + 1, visit);
            strs.swap(k, i);
        }
    }

    fn run_length(chars: &[char]) -> String {
        let mut out = String::new();
        let mut i = 0;
        while i < chars.len() {
            let j = (i..chars.len())
                .find(|&j| chars[j] != chars[i])
                .unwrap_or(chars.len());
            out.push(chars[i]);
            if j - i > 1 {
                out += &(j - i).to_string();
            }
            i = j;
        }
        out
    }

    #[test]
    fn string_matches_brute() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..2000 {
            // 8: LeetCode's alphabet, plus runs of digits long enough to clamp
            let text = if rng.below(4) == 0 {
                rng.string(0, 3, " +-") + &rng.string(9, 12, "0123456789")
            } else {
                rng.string(0, 14, " +-.0123456789a")
            };
            assert_eq!(
                Solution::my_atoi(text.clone()),
                atoi_by_rules(&text),
                "{text:?}"
            );

            // 67 and 415, checked with u128
            let (a, b) = (rng.below(1 << 60) as u128, rng.below(1 << 60) as u128);
            assert_eq!(
                Solution::add_binary(format!("{a:b}"), format!("{b:b}")),
                format!("{:b}", a + b)
            );
            let (c, d) = (rng.below(u64::MAX) as u128 * 1000, rng.below(10) as u128);
            assert_eq!(
                Solution::add_strings(c.to_string(), d.to_string()),
                (c + d).to_string()
            );
            assert_eq!(
                Solution::add_strings(d.to_string(), c.to_string()),
                (c + d).to_string()
            );

            // 409: the even part of every count, plus 1 if any count is odd
            let p = rng.string(1, 15, "aAbBc");
            let counts: Vec<i32> = "aAbBc"
                .chars()
                .map(|ch| p.matches(ch).count() as i32)
                .collect();
            let want = counts.iter().map(|v| v / 2 * 2).sum::<i32>()
                + counts.iter().any(|v| v % 2 == 1) as i32;
            for (name, f) in LONGEST {
                assert_eq!(f(p.clone()), want, "{name} {p:?}");
            }

            // 125
            let q = rng.string(1, 12, "aAbB1 ,:");
            let kept: Vec<u8> = q
                .to_lowercase()
                .bytes()
                .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                .collect();
            assert_eq!(Solution::is_palindrome(q.clone()), is_pal(&kept), "{q:?}");
            assert_eq!(
                Solution::is_palindrome_two_pointers(q.clone()),
                is_pal(&kept),
                "{q:?}"
            );

            // 680, 1216
            let v = rng.string(1, 10, "abc");
            let min_del = min_deletions_brute(&v);
            assert_eq!(Solution::valid_palindrome(v.clone()), min_del <= 1, "{v:?}");
            let k = rng.between(1, 4) as i32;
            assert_eq!(
                Solution::is_valid_palindrome(v.clone(), k),
                min_del <= k,
                "{v:?} k={k}"
            );

            // 14: the longest prefix every string starts with
            let strs: Vec<String> = (0..rng.between(1, 4))
                .map(|_| rng.string(0, 5, "ab"))
                .collect();
            let mut lcp = strs[0].clone();
            while !strs.iter().all(|x| x.starts_with(&lcp)) {
                lcp.pop();
            }
            assert_eq!(
                Solution::longest_common_prefix(strs.clone()),
                lcp,
                "{strs:?}"
            );

            // 179: the best of every order
            let pool = [0, 1, 3, 30, 34, 5, 9, 10, 100, 121, 12, 1_000_000_000];
            let nums: Vec<i32> = (0..rng.between(1, 5))
                .map(|_| pool[rng.below(pool.len() as u64) as usize])
                .collect();
            let mut strs: Vec<String> = nums.iter().map(i32::to_string).collect();
            let mut best = String::new();
            // equal lengths compare as numbers
            permutations(&mut strs, 0, &mut |p| best = best.clone().max(p.concat()));
            let best = match best.trim_start_matches('0') {
                "" => s("0"),
                t => s(t),
            };
            assert_eq!(Solution::largest_number(nums.clone()), best, "{nums:?}");

            // 1047
            let e = rng.string(1, 14, "ab");
            let mut want = e.clone();
            loop {
                let next = want.replace("aa", "").replace("bb", "");
                if next == want {
                    break;
                }
                want = next;
            }
            assert_eq!(Solution::remove_duplicates(e.clone()), want, "{e:?}");

            // 443
            let mut chars: Vec<char> = rng.string(1, 30, "ab").chars().collect();
            let want = run_length(&chars);
            let n = Solution::compress(&mut chars) as usize;
            assert_eq!(chars[..n].iter().collect::<String>(), want);
        }

        // 13: every numeral LeetCode allows
        for n in 1..=3999 {
            assert_eq!(Solution::roman_to_int(int_to_roman(n)), n, "{n}");
        }
    }

    /// each digit d becomes base-1-d, so a + complement(a) is all (base-1)s
    fn complement(digits: &str, top: u8) -> String {
        digits.bytes().map(|d| (top - d + b'0') as char).collect()
    }

    #[test]
    fn string_large_inputs() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);

        // 67 and 415 at 10^4 digits. With r random, 1r + 1(complement of r)
        // is 2^n + 2^(n-1) - 1, and 9r + 9(complement of r) is
        // 19·10^(n-1) - 1
        let r = rng.string(9999, 9999, "01");
        assert_eq!(
            Solution::add_binary(s("1") + &r, s("1") + &complement(&r, b'1')),
            s("10") + &"1".repeat(9999)
        );
        assert_eq!(
            Solution::add_binary("1".repeat(10000), s("1")),
            s("1") + &"0".repeat(10000)
        );
        let r = rng.string(9999, 9999, "0123456789");
        assert_eq!(
            Solution::add_strings(s("9") + &r, s("9") + &complement(&r, b'9')),
            s("18") + &"9".repeat(9999)
        );
        assert_eq!(
            Solution::add_strings("9".repeat(10000), s("1")),
            s("1") + &"0".repeat(10000)
        );

        // 409 at 2000
        for (name, f) in LONGEST {
            assert_eq!(f("ab".repeat(1000)), 2000, "{name}");
            assert_eq!(f("ab".repeat(999) + "cd"), 1997, "{name}"); // 998 + 998 + 1
        }

        // 49: 10^4 strings of 100 letters, in 3 anagram groups
        let strs: Vec<String> = (0..10000)
            .map(|i| (["a", "b", "c"][i % 3].to_string() + "xyz").repeat(25))
            .collect();
        assert_eq!(Solution::group_anagrams(strs).len(), 3);

        // 125 at 2·10^5
        let half = rng.string(100000, 100000, "abc,: 1");
        let rev: String = half.chars().rev().collect();
        assert!(Solution::is_palindrome(half.clone() + &rev));
        assert!(!Solution::is_palindrome(half.clone() + "x" + &rev + "y"));
        assert!(Solution::is_palindrome_two_pointers(half.clone() + &rev));
        assert!(!Solution::is_palindrome_two_pointers(
            half + "x" + &rev + "y"
        ));

        // 680 at 10^5: p is a palindrome; one extra letter on either side of
        // the first mismatch is fixable, extra letters at both ends are not
        let m = "a".repeat(49999);
        let p = m.clone() + "b" + &m;
        assert!(Solution::valid_palindrome(s(&p[..1]) + "c" + &p[1..]));
        assert!(Solution::valid_palindrome(
            s(&p[..p.len() - 1]) + "c" + &p[p.len() - 1..]
        ));
        assert!(!Solution::valid_palindrome(s("x") + &p[2..] + "y"));

        // 1216 at 1000, either side of the answer, checked against the LCS
        // method
        let text = rng.string(1000, 1000, "abcdefghijklmnopqrstuvwxyz");
        let need = min_deletions_by_lcs(&text);
        assert!(!Solution::is_valid_palindrome(text.clone(), need - 1));
        assert!(Solution::is_valid_palindrome(text, need));

        // 14: 200 strings of 200 letters sharing 199
        let common = "q".repeat(199);
        let prefixed: Vec<String> = (0..200u8)
            .map(|i| common.clone() + &((b'a' + i % 26) as char).to_string())
            .collect();
        assert_eq!(Solution::longest_common_prefix(prefixed), common);

        // 179 at 100 numbers
        let nums: Vec<i32> = (0..100).map(|i| [9, 0][i % 2]).collect();
        assert_eq!(
            Solution::largest_number(nums),
            "9".repeat(50) + &"0".repeat(50)
        );

        // 1047 at 10^5: a palindrome with no adjacent pair cascades to nothing
        let ab = "ab".repeat(25000);
        let ba: String = ab.chars().rev().collect();
        assert_eq!(Solution::remove_duplicates(ab + &ba), "");

        // 443 at 2000
        let mut chars: Vec<char> = ("a".repeat(1000) + &"b".repeat(999) + "c")
            .chars()
            .collect();
        let n = Solution::compress(&mut chars) as usize;
        assert_eq!(chars[..n].iter().collect::<String>(), "a1000b999c");
    }
}
