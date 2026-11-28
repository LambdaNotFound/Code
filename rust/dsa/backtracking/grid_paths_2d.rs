pub struct Solution;

impl Solution {
    /**
     * 37. Sudoku Solver
     *
     * Fill the first empty cell with each digit that is valid there, recurse,
     * and undo on failure. Validity scans the cell's row, column and 3 x 3 box.
     * translated from go/dsa/backtracking/grid_paths_2d.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn solve_sudoku(board: &mut Vec<Vec<char>>) {
        fn is_valid(board: &[Vec<char>], row: usize, col: usize, num: char) -> bool {
            // the cell itself is still '.', so it never matches num
            if (0..9).any(|i| board[row][i] == num || board[i][col] == num) {
                return false;
            }
            let (start_row, start_col) = (row / 3 * 3, col / 3 * 3); // sub 3 x 3 board
            !(start_row..start_row + 3)
                .any(|r| (start_col..start_col + 3).any(|c| board[r][c] == num))
        }

        fn backtrack(board: &mut [Vec<char>]) -> bool {
            for row in 0..9 {
                for col in 0..9 {
                    if board[row][col] == '.' {
                        for num in '1'..='9' {
                            // enumerate
                            if is_valid(board, row, col, num) {
                                board[row][col] = num;
                                if backtrack(board) {
                                    return true;
                                }
                                board[row][col] = '.';
                            }
                        }
                        return false;
                    }
                }
            }
            true
        }

        backtrack(board);
    }

    // Bitmask alternative: rows[r], cols[c] and boxes[b] are 9-bit masks of the
    // digits already placed, so checking a digit is one AND against their
    // union instead of a 27-cell scan. The empty cells are listed once up
    // front and backtrack(k) fills empties[k], so no call re-scans the board.
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn solve_sudoku_bitmask(board: &mut Vec<Vec<char>>) {
        struct Masks {
            rows: [u16; 9],
            cols: [u16; 9],
            boxes: [u16; 9],
        }

        fn backtrack(
            board: &mut [Vec<char>],
            empties: &[(usize, usize)],
            masks: &mut Masks,
        ) -> bool {
            let Some((&(r, c), rest)) = empties.split_first() else {
                return true;
            };
            let b = r / 3 * 3 + c / 3;
            let used = masks.rows[r] | masks.cols[c] | masks.boxes[b]; // every digit this cell can't take

            for d in 0..9u8 {
                let bit = 1u16 << d;
                if used & bit != 0 {
                    continue;
                }
                masks.rows[r] |= bit;
                masks.cols[c] |= bit;
                masks.boxes[b] |= bit;
                board[r][c] = char::from(b'1' + d);

                if backtrack(board, rest, masks) {
                    return true;
                }

                masks.rows[r] &= !bit; // undo: clear the bit
                masks.cols[c] &= !bit;
                masks.boxes[b] &= !bit;
            }
            board[r][c] = '.';
            false
        }

        let mut masks = Masks {
            rows: [0; 9],
            cols: [0; 9],
            boxes: [0; 9],
        };
        let mut empties = Vec::new();
        for (r, line) in board.iter().enumerate() {
            for (c, &cell) in line.iter().enumerate() {
                match cell.to_digit(10) {
                    Some(digit) => {
                        let bit = 1u16 << (digit - 1);
                        masks.rows[r] |= bit;
                        masks.cols[c] |= bit;
                        masks.boxes[r / 3 * 3 + c / 3] |= bit;
                    }
                    None => empties.push((r, c)),
                }
            }
        }
        backtrack(board, &empties, &mut masks);
    }

    /**
     * 51. N-Queens
     *
     * Place one queen per row; a column is valid when no earlier row has a
     * queen in the same column or on either diagonal through it. Go rebuilds
     * each row's string per placement because strings are immutable; here
     * the board is bytes, edited in place and turned into Strings only for a
     * finished board.
     * translated from go/dsa/backtracking/grid_paths_2d.go
     */
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
        fn is_valid(board: &[Vec<u8>], row: usize, col: usize) -> bool {
            let n = board.len();
            // check all rows above
            if (0..row).any(|i| board[i][col] == b'Q') {
                return false;
            }
            // to upper-left diagonal, then upper-right: zip stops at the board edge
            let upper_left = (0..row).rev().zip((0..col).rev());
            let upper_right = (0..row).rev().zip(col + 1..n);
            !upper_left
                .chain(upper_right)
                .any(|(i, j)| board[i][j] == b'Q')
        }

        fn backtrack(board: &mut [Vec<u8>], row: usize, result: &mut Vec<Vec<String>>) {
            let n = board.len();
            if row == n {
                result.push(
                    board
                        .iter()
                        .map(|line| String::from_utf8(line.clone()).expect("ASCII board"))
                        .collect(),
                );
                return;
            }
            for col in 0..n {
                if is_valid(board, row, col) {
                    board[row][col] = b'Q';
                    backtrack(board, row + 1, result);
                    board[row][col] = b'.';
                }
            }
        }

        let n = n as usize;
        let mut result = Vec::new();
        backtrack(&mut vec![vec![b'.'; n]; n], 0, &mut result);
        result
    }

    // Lookup alternative: cols[c], diag[row+col] and anti_diag[row-col+n-1]
    // record which column and diagonals already hold a queen (every cell on one
    // diagonal shares row+col, and on the other row-col), so a placement check
    // is three lookups instead of walking up the board. queens[row] holds the
    // queen's column, and strings are built only for a finished board.
    pub fn solve_n_queens_lookup(n: i32) -> Vec<Vec<String>> {
        struct Search {
            n: usize,
            queens: Vec<usize>,
            cols: Vec<bool>,
            diag: Vec<bool>,
            anti_diag: Vec<bool>,
            result: Vec<Vec<String>>,
        }

        fn backtrack(s: &mut Search, row: usize) {
            if row == s.n {
                let n = s.n;
                let board = s
                    .queens
                    .iter()
                    .map(|&c| format!("{}Q{}", ".".repeat(c), ".".repeat(n - c - 1)))
                    .collect();
                s.result.push(board);
                return;
            }
            for col in 0..s.n {
                let (d, a) = (row + col, row + s.n - 1 - col);
                if s.cols[col] || s.diag[d] || s.anti_diag[a] {
                    continue;
                }
                s.queens[row] = col;
                (s.cols[col], s.diag[d], s.anti_diag[a]) = (true, true, true);
                backtrack(s, row + 1);
                (s.cols[col], s.diag[d], s.anti_diag[a]) = (false, false, false);
            }
        }

        let n = n as usize;
        let mut search = Search {
            n,
            queens: vec![0; n],
            cols: vec![false; n],
            diag: vec![false; 2 * n - 1],
            anti_diag: vec![false; 2 * n - 1],
            result: Vec::new(),
        };
        backtrack(&mut search, 0);
        search.result
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    const PUZZLE: [&str; 9] = [
        "53..7....",
        "6..195...",
        ".98....6.",
        "8...6...3",
        "4..8.3..1",
        "7...2...6",
        ".6....28.",
        "...419..5",
        "....8..79",
    ];
    const SOLVED: [&str; 9] = [
        "534678912",
        "672195348",
        "198342567",
        "859761423",
        "426853791",
        "713924856",
        "961537284",
        "287419635",
        "345286179",
    ];
    // Arto Inkala's "hardest" puzzle, where the search backtracks deeply
    const HARD: [&str; 9] = [
        "8........",
        "..36.....",
        ".7..9.2..",
        ".5...7...",
        "....457..",
        "...1...3.",
        "..1....68",
        "..85...1.",
        ".9....4..",
    ];
    const HARD_SOLVED: [&str; 9] = [
        "812753649",
        "943682175",
        "675491283",
        "154237896",
        "369845721",
        "287169534",
        "521974368",
        "438526917",
        "796318452",
    ];

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }

    #[test]
    fn solve_sudoku() {
        // same cases as Test_solveSudoku in go/dsa/backtracking/grid_paths_2d_test.go,
        // then a hard puzzle
        let cases: &[(&str, [&str; 9], [&str; 9])] = &[
            ("case_1", PUZZLE, SOLVED),
            ("already_solved", SOLVED, SOLVED),
            ("hard", HARD, HARD_SOLVED),
        ];
        type Solve = fn(&mut Vec<Vec<char>>);
        let solutions: [(&str, Solve); 2] = [
            ("scan", Solution::solve_sudoku),
            ("bitmask", Solution::solve_sudoku_bitmask),
        ];
        for &(name, puzzle, want) in cases {
            for (solution, solve) in solutions {
                let mut board = grid(&puzzle);
                solve(&mut board);
                assert_eq!(board, grid(&want), "{solution} case {name}");
            }
        }
    }

    #[test]
    fn solve_n_queens() {
        // same cases as Test_solveNQueens in go/dsa/backtracking/grid_paths_2d_test.go
        let cases: &[(i32, &[&[&str]])] = &[
            (
                4,
                &[
                    &[".Q..", "...Q", "Q...", "..Q."],
                    &["..Q.", "Q...", "...Q", ".Q.."],
                ],
            ),
            (1, &[&["Q"]]),
            (2, &[]),
            (3, &[]),
        ];
        for &(n, want) in cases {
            assert_eq!(Solution::solve_n_queens(n), want, "scan n={n}");
            assert_eq!(Solution::solve_n_queens_lookup(n), want, "lookup n={n}");
        }
        // 8 has 92 solutions, and both versions list them in the same order
        let scan = Solution::solve_n_queens(8);
        assert_eq!(scan.len(), 92);
        assert_eq!(Solution::solve_n_queens_lookup(8), scan);
    }
}
