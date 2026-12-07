//! LeetCode hash table problems: valid sudoku

pub struct Solution;

impl Solution {
    /**
     * 36. Valid Sudoku
     *
     * Each row must contain the digits 1-9 without repetition.
     * Each column must contain the digits 1-9 without repetition.
     * Each of the nine 3 x 3 sub-boxes of the grid must contain the digits 1-9 without repetition.
     *
     * One pass, marking each digit in its row, its column and its box; a digit
     * already marked in any of the three breaks the rules. Go keeps three
     * 9 × 9 tables of booleans; here each row, column and box is one u16, with
     * bit d set once digit d has been seen. Box (i/3, j/3) is numbered
     * i/3*3 + j/3.
     *
     * Time: O(1), the board is always 9 × 9
     * Space: O(1)
     * translated from go/dsa/hash_table/valid_sudoku.go
     */
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let (mut rows, mut cols, mut boxes) = ([0u16; 9], [0u16; 9], [0u16; 9]);
        for (i, row) in board.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                let Some(digit) = cell.to_digit(10) else {
                    continue; // '.'
                };
                let bit = 1 << digit;
                let k = i / 3 * 3 + j / 3;
                if (rows[i] | cols[j] | boxes[k]) & bit != 0 {
                    return false;
                }
                rows[i] |= bit;
                cols[j] |= bit;
                boxes[k] |= bit;
            }
        }
        true
    }
}

/**
 * Tests: LeetCode's boards and one broken in each kind of unit, like Go's
 * go/dsa/hash_table/valid_sudoku_test.go, plus a check against testing every
 * row, column and box on its own.
 */
#[cfg(test)]
mod tests {
    use super::*;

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
    // LeetCode example 1, a valid partial board
    const EXAMPLE: [&str; 9] = [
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

    fn board_of(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }

    #[test]
    fn is_valid_sudoku() {
        assert!(Solution::is_valid_sudoku(board_of(&EXAMPLE)));
        let mut row_dup = board_of(&EXAMPLE);
        row_dup[0][0] = '8'; // LeetCode example 2: two 8s in the top-left box and the first column
        assert!(!Solution::is_valid_sudoku(row_dup));
        let mut col_dup = board_of(&EXAMPLE);
        col_dup[8][0] = '5'; // a second 5 in the first column only
        assert!(!Solution::is_valid_sudoku(col_dup));
        let mut box_dup = board_of(&EXAMPLE);
        box_dup[1][2] = '3'; // a second 3 in the top-left box only
        assert!(!Solution::is_valid_sudoku(box_dup));
        assert!(Solution::is_valid_sudoku(vec![vec!['.'; 9]; 9]));
        assert!(Solution::is_valid_sudoku(board_of(&SOLVED)));
    }

    /// Each row, column and box on its own.
    fn valid_by_units(board: &[Vec<char>]) -> bool {
        let unit_ok = |cells: Vec<(usize, usize)>| {
            let mut digits: Vec<char> = cells
                .into_iter()
                .map(|(i, j)| board[i][j])
                .filter(|&c| c != '.')
                .collect();
            let n = digits.len();
            digits.sort_unstable();
            digits.dedup();
            digits.len() == n
        };
        (0..9).all(|k| {
            unit_ok((0..9).map(|m| (k, m)).collect())
                && unit_ok((0..9).map(|m| (m, k)).collect())
                && unit_ok(
                    (0..9)
                        .map(|m| (k / 3 * 3 + m / 3, k % 3 * 3 + m % 3))
                        .collect(),
                )
        })
    }

    #[test]
    fn is_valid_sudoku_matches_units() {
        // the solved board with random cells blanked and a few random digits
        // written over others, which may break it
        let mut state: u64 = 36;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let mut board: Vec<Vec<char>> = SOLVED
                .iter()
                .map(|row| {
                    row.chars()
                        .map(|c| if next(2) == 0 { '.' } else { c })
                        .collect()
                })
                .collect();
            for _ in 0..next(3) {
                board[next(9) as usize][next(9) as usize] = char::from(b'1' + next(9) as u8);
            }
            assert_eq!(
                Solution::is_valid_sudoku(board.clone()),
                valid_by_units(&board),
                "{board:?}"
            );
        }
    }
}
