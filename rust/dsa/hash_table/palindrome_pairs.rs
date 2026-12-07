//! LeetCode hash table problems: palindrome pairs

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 336. Palindrome Pairs
     *
     * Case 1: If s1 is a blank string,
     *    then for any string that is palindrome s2, s1+s2 and s2+s1 are palindrome. <= "" + a, a + ""
     *
     * Case 2: If s2 is the reversing string of s1,
     *    then s1+s2 and s2+s1 are palindrome. <= abc + cba, cba + abc
     *
     * Case 3: If s1[0:cut] is palindrome and there exists s2 is the reversing string of s1[cut:],
     *    then s2+s1 is palindrome. <= fed + abadef
     *
     * Case 4: If s1[cut:] is palindrome and there exists s2 is the reversing string of s1[0:cut],
     *    then s1+s2 is palindrome. <= abcded + cba
     *
     * reversed maps each word's reverse to its index, so each case is one
     * lookup; prefixes and suffixes are &str slices of the word, and the words
     * are lowercase letters, so slicing by byte is safe.
     *
     * Time: O(n × k²), k the longest word
     * Space: O(n × k) for the map
     * translated from go/dsa/hash_table/palindrome_pairs.go
     */
    pub fn palindrome_pairs(words: Vec<String>) -> Vec<Vec<i32>> {
        fn is_palindrome(s: &str) -> bool {
            s.bytes().eq(s.bytes().rev())
        }

        let reversed: HashMap<String, usize> = words
            .iter()
            .enumerate()
            .map(|(i, w)| (w.chars().rev().collect(), i))
            .collect();
        let mut pairs = Vec::new();
        let mut add = |a: usize, b: usize| pairs.push(vec![a as i32, b as i32]);
        for (i, word) in words.iter().enumerate() {
            if let Some(&blank) = reversed.get("")
                && blank != i
                && is_palindrome(word)
            {
                add(i, blank); // case 1
                add(blank, i);
            }
            if let Some(&mirror) = reversed.get(word.as_str())
                && mirror != i
            {
                add(i, mirror); // case 2, once from each side
            }
            for cut in 1..word.len() {
                let (prefix, suffix) = word.split_at(cut);
                if let Some(&j) = reversed.get(suffix)
                    && j != i
                    && is_palindrome(prefix)
                {
                    add(j, i); // case 3
                }
                if let Some(&j) = reversed.get(prefix)
                    && j != i
                    && is_palindrome(suffix)
                {
                    add(i, j); // case 4
                }
            }
        }
        pairs
    }
}

/**
 * Tests: Go's cases from go/dsa/hash_table/palindrome_pairs_test.go, and
 * checks against trying every pair, on random words and on 1,500 words.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn every_pair(words: &[String]) -> Vec<Vec<i32>> {
        let mut pairs = Vec::new();
        for (i, a) in words.iter().enumerate() {
            for (j, b) in words.iter().enumerate() {
                let joined = format!("{a}{b}");
                if i != j && joined.bytes().eq(joined.bytes().rev()) {
                    pairs.push(vec![i as i32, j as i32]);
                }
            }
        }
        pairs
    }

    fn sorted(mut pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        pairs.sort();
        pairs
    }

    #[test]
    fn palindrome_pairs() {
        // same cases as Test_palindromePairs in go/dsa/hash_table/palindrome_pairs_test.go
        type Case = (&'static [&'static str], &'static [[i32; 2]]);
        let cases: [Case; 6] = [
            (
                &["abcd", "dcba", "lls", "s", "sssll"],
                &[[0, 1], [1, 0], [3, 2], [2, 4]],
            ),
            (&["bat", "tab", "cat"], &[[0, 1], [1, 0]]),
            (&["a", ""], &[[0, 1], [1, 0]]),
            (&["aa", "bb"], &[]),
            (&["abc"], &[]),
            (&["abcxyx", "cba"], &[[0, 1]]),
        ];
        for (words, want) in cases {
            let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            let want: Vec<Vec<i32>> = want.iter().map(|p| p.to_vec()).collect();
            assert_eq!(
                sorted(Solution::palindrome_pairs(words.clone())),
                sorted(want),
                "{words:?}"
            );
        }
    }

    #[test]
    fn palindrome_pairs_match_every_pair() {
        let mut state: u64 = 336;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let target = 1 + next(8) as usize;
            let mut words: Vec<String> = Vec::new();
            for _ in 0..50 {
                // lengths 0 to 3, so "" turns up too; LeetCode's words are unique
                let word: String = (0..next(4))
                    .map(|_| if next(2) == 0 { 'a' } else { 'b' })
                    .collect();
                if !words.contains(&word) {
                    words.push(word);
                }
                if words.len() == target {
                    break;
                }
            }
            assert_eq!(
                sorted(Solution::palindrome_pairs(words.clone())),
                sorted(every_pair(&words)),
                "{words:?}"
            );
        }
    }

    #[test]
    fn palindrome_pairs_many_words() {
        // 1,500 distinct words over two letters, up to 11 long
        let mut state: u64 = 5000;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        let mut words = std::collections::BTreeSet::new();
        while words.len() < 1500 {
            words.insert(
                (0..1 + next(11))
                    .map(|_| if next(2) == 0 { 'a' } else { 'b' })
                    .collect::<String>(),
            );
        }
        let words: Vec<String> = words.into_iter().collect();
        assert_eq!(
            sorted(Solution::palindrome_pairs(words.clone())),
            sorted(every_pair(&words))
        );
    }
}
