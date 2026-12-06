//! LeetCode design problems: shortest word distance

use std::collections::HashMap;

/**
 * 244. Shortest Word Distance II
 *
 * Design a data structure that will be initialized with a string array, and then it should answer queries of the shortest distance between two different words.
 * Implement the WordDistance class:
 *
 * WordDistance(String[] wordsDict) initializes the object with the string array
 * int shortest(String word1, String word2) returns the shortest distance between the two words in the array
 *
 * Index each word's positions once; a query merges the two sorted position
 * lists with two pointers, always advancing the smaller position.
 *
 * Time: constructor O(n); shortest O(a + b) for the a and b positions of the two words
 * Space: O(n)
 * translated from go/dsa/design/word_distance.go
 */
pub struct WordDistance {
    word_index: HashMap<String, Vec<usize>>,
}

impl WordDistance {
    pub fn new(words_dict: Vec<String>) -> Self {
        let mut word_index: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, word) in words_dict.into_iter().enumerate() {
            word_index.entry(word).or_default().push(i);
        }
        WordDistance { word_index }
    }

    pub fn shortest(&self, word1: String, word2: String) -> i32 {
        let (list1, list2) = (&self.word_index[&word1], &self.word_index[&word2]);
        let (mut i, mut j) = (0, 0);
        let mut min_dist = usize::MAX;
        while i < list1.len() && j < list2.len() {
            let (a, b) = (list1[i], list2[j]);
            min_dist = min_dist.min(a.abs_diff(b));
            if a > b {
                j += 1;
            } else {
                i += 1;
            }
        }
        min_dist as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/design/word_distance_test.go, plus edge cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest() {
        type Queries = &'static [(&'static str, &'static str, i32)];
        let cases: [(&[&str], Queries); 7] = [
            // same cases as the Test_WordDistance* tests in go/dsa/design/word_distance_test.go
            (
                &["practice", "makes", "perfect", "coding", "makes"],
                &[("coding", "practice", 3), ("makes", "coding", 1)],
            ),
            (&["a", "b", "a", "b"], &[("a", "b", 1)]),
            (
                &["a", "c", "b", "b", "a"],
                &[("a", "b", 1), ("a", "b", 1), ("a", "c", 1)],
            ),
            (
                &["x", "y", "z"],
                &[("x", "y", 1), ("x", "z", 2), ("y", "z", 1)],
            ),
            (&["a", "b"], &[("b", "a", 1)]),
            (&["a", "x", "x", "x", "b", "a"], &[("a", "b", 1)]), // the closer a comes after b
            (&["a", "a", "a", "b"], &[("a", "b", 1), ("b", "a", 1)]),
        ];
        for (words, queries) in cases {
            let wd = WordDistance::new(words.iter().map(|w| w.to_string()).collect());
            for &(word1, word2, want) in queries {
                assert_eq!(
                    wd.shortest(word1.into(), word2.into()),
                    want,
                    "{words:?} {word1} {word2}"
                );
            }
        }
    }
}
