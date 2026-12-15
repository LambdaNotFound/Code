use std::collections::HashSet;

pub struct Solution;

impl Solution {
    /**
     * 79. Word Search
     *
     * Given an m x n grid of characters board and a string word, return true if word exists in the grid.
     *
     * Time: O(m * n * 3^L) Space: O(m * n) visited, O(L) call stack
     * translated from go/dsa/backtracking/word_search.go
     */
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

        fn dfs(
            board: &[Vec<char>],
            word: &[char],
            visited: &mut [Vec<bool>],
            row: usize,
            col: usize,
            pos: usize,
        ) -> bool {
            if pos == word.len() {
                return true;
            }
            // a step off the top or left edge wraps to usize::MAX, so this catches it too
            if row >= board.len() || col >= board[0].len() {
                return false;
            }
            if visited[row][col] || board[row][col] != word[pos] {
                return false;
            }

            visited[row][col] = true;
            let found = DIRS.iter().any(|&(dr, dc)| {
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                dfs(board, word, visited, r, c, pos + 1)
            });
            visited[row][col] = false;
            found
        }

        let word: Vec<char> = word.chars().collect();
        let (m, n) = (board.len(), board[0].len());
        let mut visited = vec![vec![false; n]; m];
        (0..m).any(|i| (0..n).any(|j| dfs(&board, &word, &mut visited, i, j, 0)))
    }

    // mark a cell as visited by overwriting it in place, then restore it:
    // no visited matrix, so O(L) space for the call stack only
    pub fn exist_claude(mut board: Vec<Vec<char>>, word: String) -> bool {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

        fn backtrack(
            board: &mut [Vec<char>],
            word: &[char],
            row: usize,
            col: usize,
            pos: usize,
        ) -> bool {
            if pos == word.len() {
                return true;
            }
            if row >= board.len() || col >= board[0].len() {
                return false;
            }
            if board[row][col] != word[pos] {
                return false; // also rejects a visited '#'
            }

            let temp = board[row][col];
            board[row][col] = '#';
            let found = DIRS.iter().any(|&(dr, dc)| {
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                backtrack(board, word, r, c, pos + 1)
            });
            board[row][col] = temp; // restore for other paths
            found
        }

        let word: Vec<char> = word.chars().collect();
        let (m, n) = (board.len(), board[0].len());
        (0..m).any(|row| (0..n).any(|col| backtrack(&mut board, &word, row, col, 0)))
    }

    /**
     * 212. Word Search II
     *
     * Backtracking w/ Trie
     *
     * A node that ends a word stores the word itself, so the DFS never
     * rebuilds the prefix. A found word is taken out of the trie (no
     * duplicates), and a node left empty is dropped from its parent, so later
     * searches skip dead branches.
     * translated from go/dsa/backtracking/word_search.go
     */
    pub fn find_words(mut board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

        fn backtrack(
            board: &mut [Vec<char>],
            row: usize,
            col: usize,
            parent: &mut TrieNode,
            res: &mut Vec<String>,
        ) {
            // a step off the top or left edge wraps to usize::MAX, so this catches it too
            if row >= board.len() || col >= board[0].len() {
                return;
            }
            let ch = board[row][col];
            if !ch.is_ascii_lowercase() {
                return; // '#' marks a cell already on this path
            }
            let idx = (ch as u8 - b'a') as usize;
            // single trie lookup — replaces both Search and StartsWith
            let Some(node) = parent.children[idx].as_deref_mut() else {
                return; // prefix not in trie — prune this path
            };

            // word found — take it out of the trie to prevent duplicates
            if let Some(word) = node.word.take() {
                res.push(word);
            }

            board[row][col] = '#'; // mark visited via board modification
            for (dr, dc) in DIRS {
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                backtrack(board, r, c, node, res);
            }
            board[row][col] = ch; // restore cell

            // prune dead trie branch so future DFS calls skip exhausted subtrees
            if node.is_empty() {
                parent.children[idx] = None;
            }
        }

        let mut trie = TrieNode::default();
        for word in words {
            trie.insert(word);
        }

        let mut res = Vec::new();
        for row in 0..board.len() {
            for col in 0..board[0].len() {
                backtrack(&mut board, row, col, &mut trie, &mut res);
            }
        }
        res
    }

    // naive approach: DFS every path from every cell, growing one prefix
    // String (push on the way down, pop on the way back), and check each
    // prefix against a set of the words. No trie means no pruning, so it
    // explores every path on the board.
    pub fn find_words_naive(mut board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        const DIRS: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

        fn dfs(
            board: &mut [Vec<char>],
            row: usize,
            col: usize,
            prefix: &mut String,
            word_set: &mut HashSet<String>,
            result: &mut Vec<String>,
        ) {
            let original = board[row][col];
            if original == '.' {
                return;
            }
            prefix.push(original);
            if word_set.remove(prefix.as_str()) {
                result.push(prefix.clone());
            }

            board[row][col] = '.';
            for (dr, dc) in DIRS {
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r < board.len() && c < board[0].len() {
                    dfs(board, r, c, prefix, word_set, result);
                }
            }
            board[row][col] = original;
            prefix.pop();
        }

        let mut word_set: HashSet<String> = words.into_iter().collect();
        let mut result = Vec::new();
        let mut prefix = String::new();
        for row in 0..board.len() {
            for col in 0..board[0].len() {
                dfs(
                    &mut board,
                    row,
                    col,
                    &mut prefix,
                    &mut word_set,
                    &mut result,
                );
            }
        }
        result
    }
}

/// Trie node for 212: children by letter, and the word itself at a node that
/// ends one. Go's version keys children with a map; 26 slots is the usual
/// faster choice for lowercase input.
#[derive(Default)]
struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    word: Option<String>,
}

impl TrieNode {
    fn insert(&mut self, word: String) {
        let mut node = self;
        for b in word.bytes() {
            node = node.children[(b - b'a') as usize].get_or_insert_with(Box::default);
        }
        node.word = Some(word); // store word at terminal node
    }

    fn is_empty(&self) -> bool {
        self.word.is_none() && self.children.iter().all(Option::is_none)
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn exist() {
        const GRID: &[&str] = &["ABCE", "SFCS", "ADEE"];
        // same cases as Test_existClaude in
        // go/dsa/backtracking/word_search_test.go, then extra edge cases
        let cases: &[(&str, &[&str], &str, bool)] = &[
            ("found_zigzag", GRID, "ABCCED", true),
            ("found_straight", GRID, "SEE", true),
            ("not_found_reuse", GRID, "ABCB", false),
            ("single_cell_match", &["Z"], "Z", true),
            ("single_cell_no_match", &["Z"], "A", false),
            ("vertical_path", &["A", "B", "C"], "ABC", true),
            ("word_longer_than_grid", &["AB", "CD"], "ABCDE", false),
            ("right_down_left", &["AB", "CD"], "ABDC", true),
            ("diagonal", &["AB", "CD"], "ABCD", false),
            ("too_few_cells", &["AA"], "AAA", false),
            ("later_branch", &["CAA", "AAA", "BCD"], "AAB", true),
            (
                "cell_freed_by_backtracking",
                &["ABCE", "SFES", "ADEE"],
                "ABCESEEEFS",
                true,
            ),
        ];
        type Method = fn(Vec<Vec<char>>, String) -> bool;
        let methods: &[(&str, Method)] = &[
            ("visited", Solution::exist),
            ("in_place", Solution::exist_claude),
        ];
        for &(name, rows, word, expected) in cases {
            for &(method, f) in methods {
                let board = rows.iter().map(|r| r.chars().collect()).collect();
                assert_eq!(
                    f(board, word.to_string()),
                    expected,
                    "case {name}, {method}"
                );
            }
        }
    }

    #[test]
    fn find_words() {
        const GRID: &[&str] = &["oaan", "etae", "ihkr", "iflv"];
        // same cases as Test_findWords and Test_findWordsNaive in
        // go/dsa/backtracking/word_search_test.go, then a word that is a
        // prefix of another
        type Strs = &'static [&'static str];
        let cases: &[(&str, Strs, Strs, Strs)] = &[
            (
                "leetcode_example_1",
                GRID,
                &["oath", "pea", "eat", "rain"],
                &["eat", "oath"],
            ),
            ("leetcode_example_2", &["ab", "cd"], &["abcb"], &[]),
            ("single_word_found", &["abc", "def"], &["abc"], &["abc"]),
            (
                "duplicate_word_found_once",
                &["ab", "cd"],
                &["ab", "ab"],
                &["ab"],
            ),
            ("no_words_found", &["ab"], &["xyz"], &[]),
            ("single_cell_match", &["a"], &["a"], &["a"]),
            ("single_cell_no_match", &["a"], &["b"], &[]),
            ("word_on_board_twice_found_once", &["aa"], &["a"], &["a"]),
            ("path_turns_corners", &["ab", "dc"], &["abcd"], &["abcd"]),
            ("single_cell_match", &["z"], &["z"], &["z"]),
            (
                "prefix_of_another",
                &["abc"],
                &["ab", "abc"],
                &["ab", "abc"],
            ),
        ];
        type Method = fn(Vec<Vec<char>>, Vec<String>) -> Vec<String>;
        let methods: &[(&str, Method)] = &[
            ("trie", Solution::find_words),
            ("naive", Solution::find_words_naive),
        ];
        for &(name, rows, words, want) in cases {
            for &(method, f) in methods {
                let board = rows.iter().map(|r| r.chars().collect()).collect();
                let words = words.iter().map(|w| w.to_string()).collect();
                let mut got = f(board, words);
                got.sort();
                assert_eq!(got, want, "case {name}, {method}");
            }
        }
    }
}
