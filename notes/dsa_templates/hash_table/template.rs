//! Hash maps and sets: complement lookup, grouping by a canonical key, run
//! detection with a set, and counting with a fixed array.
//! Lines marked SLOT change from problem to problem.

use std::collections::{HashMap, HashSet};

/// Indices `i < j` with `nums[i] + nums[j] == target`, one pass. 1, 219.
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen: HashMap<i32, usize> = HashMap::with_capacity(nums.len()); // value → index
    for (j, &v) in nums.iter().enumerate() {
        if let Some(&i) = seen.get(&(target - v)) {
            // SLOT: what partner to look up
            return Some((i, j));
        }
        seen.insert(v, j); // after the lookup, so v never pairs with itself
    }
    None
}

/// Groups anagrams by a canonical key, in first-seen order. `[u8; 26]` is
/// `Hash + Eq`, so a letter count is a valid key. 49, 249.
pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut index: HashMap<[u8; 26], usize> = HashMap::new(); // key → position in groups
    let mut groups: Vec<Vec<String>> = Vec::new();
    for &w in words {
        let mut key = [0u8; 26]; // SLOT: the canonical form
        for b in w.bytes() {
            key[(b - b'a') as usize] += 1;
        }
        let i = *index.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[i].push(w.to_string());
    }
    groups
}

/// Longest run of consecutive integers in O(n). 128.
pub fn longest_consecutive(nums: &[i32]) -> usize {
    let values: HashSet<i32> = nums.iter().copied().collect();
    values
        .iter()
        .filter(|&&v| !values.contains(&(v - 1))) // only the start of a run
        .map(|&v| (v..).take_while(|x| values.contains(x)).count())
        .max()
        .unwrap_or(0)
}

/// Can `ransom` be built from `magazine`'s letters? 383, 242, 387.
pub fn can_construct(ransom: &str, magazine: &str) -> bool {
    let mut count = [0i32; 26];
    for b in magazine.bytes() {
        count[(b - b'a') as usize] += 1;
    }
    ransom.bytes().all(|b| {
        let c = &mut count[(b - b'a') as usize];
        *c -= 1;
        *c >= 0 // SLOT: the balance check
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complement() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
        assert_eq!(two_sum(&[3], 6), None);
    }

    #[test]
    fn grouping() {
        let got = group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"]);
        assert_eq!(
            got,
            [vec!["eat", "tea", "ate"], vec!["tan", "nat"], vec!["bat"]]
        );
    }

    #[test]
    fn runs_and_counts() {
        assert_eq!(longest_consecutive(&[100, 4, 200, 1, 3, 2]), 4);
        assert_eq!(longest_consecutive(&[]), 0);
        assert!(can_construct("aa", "aab"));
        assert!(!can_construct("aa", "ab"));
    }
}
