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
}
