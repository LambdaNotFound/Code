use std::collections::{HashSet, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 127. Word Ladder
     *
     * BFS over words that differ by one letter. Trying all 26 letters in each
     * position costs O(26 * L) lookups per word, however long the list is.
     *
     * Words are lowercase ASCII, so they are kept as bytes and edited in
     * place, with no new string per candidate. take() moves a found word out
     * of the set and into the queue, so each word is queued only once, with
     * no copy.
     *
     * Time: O(N * 26 * L^2) (hashing each word is O(L)) Space: O(N * L)
     * translated from go/dsa/bfs/word_ladder.go
     */
    pub fn ladder_length(begin_word: String, end_word: String, word_list: Vec<String>) -> i32 {
        let mut words: HashSet<Vec<u8>> = word_list.into_iter().map(String::into_bytes).collect();
        let (begin, end) = (begin_word.into_bytes(), end_word.into_bytes());
        words.remove(&begin); // already visited
        let mut queue = VecDeque::from([(begin, 1)]);

        while let Some((mut word, length)) = queue.pop_front() {
            if word == end {
                return length;
            }
            for i in 0..word.len() {
                let original = word[i];
                for ch in b'a'..=b'z' {
                    word[i] = ch;
                    if let Some(next) = words.take(&word) {
                        queue.push_back((next, length + 1));
                    }
                }
                word[i] = original;
            }
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn ladder_length() {
        let cases: &[(&str, &str, &[&str], i32)] = &[
            // same cases as Test_ladderLength and TestLadderLength in
            // go/dsa/bfs/word_ladder_test.go
            ("hit", "cog", &["hot", "dot", "dog", "lot", "log", "cog"], 5),
            ("hit", "cog", &["hot", "dot", "dog", "lot", "log"], 0), // no "cog"
            (
                "ymain",
                "oecij",
                &[
                    "ymann", "yycrj", "oecij", "ymcnj", "yzcrj", "yycij", "xecij", "yecij",
                    "ymanj", "yzcnj", "ymain",
                ],
                10,
            ),
            ("a", "a", &["a"], 1),
            ("a", "c", &["a", "b", "c"], 2),
            ("hit", "cog", &["hot", "dot", "tod", "hog", "hop"], 0),
            ("talk", "tail", &["tall", "tail", "balk", "tark"], 3),
        ];
        for &(begin, end, words, want) in cases {
            let words = words.iter().map(|word| word.to_string()).collect();
            let got = Solution::ladder_length(begin.to_string(), end.to_string(), words);
            assert_eq!(got, want, "{begin} to {end}");
        }
    }
}
