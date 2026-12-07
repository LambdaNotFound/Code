//! LeetCode hash table problems: two sum, ransom note, valid anagram, and a
//! digit-count encoding

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 1. Two Sum
     *
     * one-pass, to avoid using same number twice
     * translated from go/dsa/hash_table/hashmap.go; Go's nil becomes an empty Vec
     */
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut complements: HashMap<i32, i32> = HashMap::with_capacity(nums.len());
        for (i, &num) in nums.iter().enumerate() {
            if let Some(&index) = complements.get(&(target - num)) {
                return vec![index, i as i32];
            }
            complements.insert(num, i as i32);
        }
        vec![]
    }

    /**
     * 383. Ransom Note
     *
     * Return whether ransomNote can be built from magazine's letters, each
     * used once. Count the magazine's letters, then spend one per letter of
     * the note; both are lowercase, so 26 counters do.
     *
     * Time: O(m + n)
     * Space: O(1)
     * translated from go/dsa/hash_table/hashmap.go
     */
    pub fn can_construct(ransom_note: String, magazine: String) -> bool {
        let mut supply = [0; 26];
        for b in magazine.bytes() {
            supply[(b - b'a') as usize] += 1;
        }
        ransom_note.bytes().all(|b| {
            let left = &mut supply[(b - b'a') as usize];
            *left -= 1;
            *left >= 0
        })
    }

    /**
     * 242. Valid Anagram
     *
     * Return whether t is an anagram of s. Count s's characters up and t's
     * down; every count must end at zero, which also rules out different
     * lengths. LeetCode's follow-up asks about Unicode, as Go's map[rune] and
     * its tests do, so this counts chars in a map rather than 26 letters.
     *
     * Time: O(n)
     * Space: O(k) for k distinct characters
     * translated from go/dsa/hash_table/hashmap.go
     */
    pub fn is_anagram(s: String, t: String) -> bool {
        let mut counts: HashMap<char, i32> = HashMap::new();
        for ch in s.chars() {
            *counts.entry(ch).or_default() += 1;
        }
        for ch in t.chars() {
            *counts.entry(ch).or_default() -= 1;
        }
        counts.values().all(|&count| count == 0)
    }
}

/**
 * Encode a code into a new string where, for each digit d at index i, "nd" is
 * appended, n being the number of occurrences of d from index i on. Not a
 * LeetCode problem.
 *
 * Input String: "13612344"
 * Expected Output: "2123161112132414"
 *
 * Count every character first; each one then writes its count from here on
 * and spends one, into one growing String.
 *
 * Time: O(n)
 * Space: O(n) for the output
 * translated from go/dsa/hash_table/hashmap.go (encode)
 */
pub fn encode(s: &str) -> String {
    let mut left: HashMap<char, usize> = HashMap::new();
    for ch in s.chars() {
        *left.entry(ch).or_default() += 1;
    }
    let mut out = String::with_capacity(2 * s.len());
    for ch in s.chars() {
        let count = left.get_mut(&ch).expect("counted above");
        out.push_str(&count.to_string());
        out.push(ch);
        *count -= 1;
    }
    out
}

/**
 * Tests: Go's cases from go/dsa/hash_table/hashmap_test.go.
 */
#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn two_sum() {
        // same cases as Test_twoSum in go/dsa/hash_table/hashmap_test.go
        let cases: &[(&str, &[i32], i32, &[i32])] = &[
            ("basic_case", &[2, 7, 11, 15], 9, &[0, 1]),
            ("another_case", &[3, 2, 4], 6, &[1, 2]),
            ("repeated_numbers", &[3, 3], 6, &[0, 1]),
            ("larger_array", &[1, 2, 3, 4, 5, 6], 11, &[4, 5]),
            ("negatives", &[-1, -2, -3, -4, -5], -8, &[2, 4]),
            ("target_zero", &[-3, 3, 1], 0, &[0, 1]),
            ("answer_at_end", &[1, 2, 3, 4], 7, &[2, 3]),
            ("zero_and_value", &[0, 4, 3, 0], 0, &[0, 3]),
            ("no_solution", &[1, 2, 3], 10, &[]),
        ];
        for &(name, nums, target, expected) in cases {
            assert_eq!(
                Solution::two_sum(nums.to_vec(), target),
                expected,
                "case {name}"
            );
        }
    }

    #[test]
    fn can_construct() {
        // same cases as Test_canConstruct in go/dsa/hash_table/hashmap_test.go
        let cases = [
            ("a", "b", false),
            ("aa", "ab", false),
            ("aa", "aab", true),
            ("", "abc", true),
            ("", "", true),
            ("abc", "aabbcc", true),
            ("aab", "aab", true),
            ("aab", "ab", false),
            ("hello", "hellohello", true),
        ];
        for (note, magazine, want) in cases {
            assert_eq!(
                Solution::can_construct(note.to_string(), magazine.to_string()),
                want,
                "{note} {magazine}"
            );
        }
    }

    #[test]
    fn is_anagram() {
        // same cases as Test_isAnagram in go/dsa/hash_table/hashmap_test.go
        let cases = [
            ("anagram", "nagaram", true),
            ("rat", "car", false),
            ("abc", "ab", false), // different lengths
            ("", "", true),
            ("a", "á", false), // Unicode, LeetCode's follow-up
            ("a", "A", false), // case-sensitive
            ("abcdabcd", "dcbaabcd", true),
        ];
        for (s, t, want) in cases {
            assert_eq!(
                Solution::is_anagram(s.to_string(), t.to_string()),
                want,
                "{s} {t}"
            );
        }
    }

    #[test]
    fn encode_cases() {
        // same cases as Test_encode in go/dsa/hash_table/hashmap_test.go
        let cases = [
            ("13612344", "2123161112132414"),
            ("aaa", "3a2a1a"),
            ("abc", "1a1b1c"),
            ("z", "1z"),
            ("aabb", "2a1a2b1b"),
            ("aba", "2a1b1a"),
        ];
        for (s, want) in cases {
            assert_eq!(super::encode(s), want, "{s}");
        }
    }
}
