use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 49. Group Anagrams
     *
     * Anagrams sort to the same string, so the sorted string keys the group.
     * Time: O(n * k log k) for n strings of length up to k, Space: O(n * k)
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
}

#[cfg(test)]
mod tests {
    use super::Solution;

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
}
