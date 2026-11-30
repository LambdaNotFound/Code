//! Bidirectional BFS
//!
//! 1. TWO FRONTIERS    — the newest level of each search
//! 2. EXPAND SMALLER   — keeps the search balanced, prevents explosion
//! 3. MEETING CHECK    — stop when the new level touches the other frontier
//!
//! Go keeps the distance to every visited node and adds the two sides when
//! they meet. Both searches here advance a whole level at a time, so the
//! number of levels expanded is already the distance, and sets are enough. The
//! first meeting is always on the other side's newest level: an older one
//! would have met sooner.

use std::collections::HashSet;
use std::mem::swap;

pub struct Solution;

impl Solution {
    /**
     * 127. Word Ladder
     *
     * Bidirectional BFS. Unvisited words stay in one shared set: a word both
     * sides could reach ends the search, so they never compete for one.
     * take() moves each found word from that set into the next level.
     *
     * Time: O(N * 26 * L^2) Space: O(N * L), but usually far fewer words
     * visited than one-way BFS
     * translated from go/dsa/bfs/bidirectional_bfs.go
     */
    pub fn ladder_length_bidirectional_bfs(
        begin_word: String,
        end_word: String,
        word_list: Vec<String>,
    ) -> i32 {
        let mut words: HashSet<Vec<u8>> = word_list.into_iter().map(String::into_bytes).collect();
        let (begin, end) = (begin_word.into_bytes(), end_word.into_bytes());
        if !words.remove(&end) {
            return 0;
        }
        words.remove(&begin);

        let (mut front, mut back) = (HashSet::from([begin]), HashSet::from([end]));
        let mut length = 1;
        while !front.is_empty() && !back.is_empty() {
            if front.len() > back.len() {
                swap(&mut front, &mut back);
            }

            length += 1;
            let mut next_front = HashSet::new();
            for mut word in front {
                for i in 0..word.len() {
                    let original = word[i];
                    for ch in b'a'..=b'z' {
                        word[i] = ch;
                        if back.contains(&word) {
                            return length;
                        }
                        next_front.extend(words.take(&word));
                    }
                    word[i] = original;
                }
            }
            front = next_front;
        }
        0
    }

    /**
     * 1197. Minimum Knight Moves
     *
     * Bidirectional BFS on an infinite board. Each side needs its own visited
     * set here. A knight can reach every square, so the search always ends
     * and loop needs no return after it.
     *
     * Time: O(d^2) Space: O(d^2), where d is the answer
     * translated from go/dsa/bfs/bidirectional_bfs.go
     */
    pub fn min_knight_moves(x: i32, y: i32) -> i32 {
        const MOVES: [(i32, i32); 8] = [
            (1, 2),
            (2, 1),
            (-1, 2),
            (-2, 1),
            (1, -2),
            (2, -1),
            (-1, -2),
            (-2, -1),
        ];
        if (x, y) == (0, 0) {
            return 0;
        }

        // knight moves are symmetric, so use the target in the first quadrant
        let mut front = HashSet::from([(0, 0)]);
        let mut back = HashSet::from([(x.abs(), y.abs())]);
        let (mut seen_front, mut seen_back) = (front.clone(), back.clone());
        let mut steps = 0;
        loop {
            if front.len() > back.len() {
                swap(&mut front, &mut back);
                swap(&mut seen_front, &mut seen_back);
            }

            steps += 1;
            front = front
                .iter()
                .flat_map(|&(a, b)| MOVES.map(|(da, db)| (a + da, b + db)))
                .filter(|pos| !seen_front.contains(pos))
                .collect();
            if !front.is_disjoint(&back) {
                return steps;
            }
            seen_front.extend(&front);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn ladder_length_bidirectional_bfs() {
        let cases: &[(&str, &str, &[&str], i32)] = &[
            // same cases as Test_ladderLengthBidirectionalBFS in
            // go/dsa/bfs/bidirectional_bfs_test.go
            ("hit", "cog", &["hot", "dot", "dog", "lot", "log", "cog"], 5),
            ("hit", "cog", &["hot", "dot", "dog", "lot", "log"], 0), // no "cog"
            ("abc", "xyz", &["xyz"], 0),                             // no path to it
            (
                "ymain",
                "oecij",
                &[
                    "ymann", "yycrj", "oecij", "ymcnj", "yzcrj", "yycij", "xecij", "yecij",
                    "ymanj", "yzcnj", "ymain",
                ],
                10,
            ),
            ("a", "c", &["a", "b", "c"], 2), // one step
        ];
        for &(begin, end, words, want) in cases {
            let words = words.iter().map(|word| word.to_string()).collect();
            let got = Solution::ladder_length_bidirectional_bfs(
                begin.to_string(),
                end.to_string(),
                words,
            );
            assert_eq!(got, want, "{begin} to {end}");
        }
    }

    #[test]
    fn min_knight_moves() {
        let cases = [
            // same cases as Test_minKnightMoves in go/dsa/bfs/bidirectional_bfs_test.go
            (0, 0, 0),
            (2, 1, 1),
            (5, 5, 4),
            (-2, -1, 1),
            (100, 100, 68),
            (1, 1, 2), // (0,0) → (2,-1) → (1,1): leaves the first quadrant
            (1, 0, 3),
            (0, -300, 150), // as far as the constraints allow
        ];
        for (x, y, want) in cases {
            assert_eq!(Solution::min_knight_moves(x, y), want, "({x}, {y})");
        }
    }
}
