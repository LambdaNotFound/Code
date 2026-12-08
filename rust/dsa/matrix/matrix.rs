//! LeetCode matrix problems: spiral order, set matrix zeroes, rotate image

pub struct Solution;

impl Solution {
    /**
     * 54. Spiral Matrix
     *
     * Peel the matrix ring by ring: walk the top row left to right, the right
     * column down, the bottom row right to left and the left column up, moving
     * that side's bound inward after each walk. The bounds are half-open
     * (rows top..bottom, columns left..right are unread), so no usize goes
     * below 0. The count is checked before every walk: when the last ring is a
     * single row or column, the walk back along it would read its cells a
     * second time.
     *
     * Time: O(m × n)
     * Space: O(1) besides the output
     * translated from go/dsa/matrix/matrix.go
     */
    pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let (m, n) = (matrix.len(), matrix[0].len());
        let mut res = Vec::with_capacity(m * n);
        let (mut top, mut bottom, mut left, mut right) = (0, m, 0, n);
        for side in (0..4).cycle() {
            if res.len() == m * n {
                break;
            }
            match side {
                0 => {
                    res.extend_from_slice(&matrix[top][left..right]); // top row
                    top += 1;
                }
                1 => {
                    res.extend((top..bottom).map(|r| matrix[r][right - 1])); // right column
                    right -= 1;
                }
                2 => {
                    res.extend(matrix[bottom - 1][left..right].iter().rev()); // bottom row
                    bottom -= 1;
                }
                _ => {
                    res.extend((top..bottom).rev().map(|r| matrix[r][left])); // left column
                    left += 1;
                }
            }
        }
        res
    }

    /**
     * 73. Set Matrix Zeroes
     *
     * Record which rows and columns hold a zero in one pass, then zero them.
     * Zeroing during the first pass would spread: each new zero would mark its
     * own row and column. A whole row is zeroed with fill.
     *
     * Time: O(m × n)
     * Space: O(m + n) for the row and column flags
     * translated from go/dsa/matrix/matrix.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
        let mut rows = vec![false; matrix.len()];
        let mut cols = vec![false; matrix[0].len()];
        for (i, row) in matrix.iter().enumerate() {
            for (j, &value) in row.iter().enumerate() {
                if value == 0 {
                    rows[i] = true;
                    cols[j] = true;
                }
            }
        }
        for (row, &zero_row) in matrix.iter_mut().zip(&rows) {
            if zero_row {
                row.fill(0);
                continue;
            }
            for (cell, &zero_col) in row.iter_mut().zip(&cols) {
                if zero_col {
                    *cell = 0;
                }
            }
        }
    }

    // set_zeroes_markers, LeetCode's O(1)-space follow-up, keeps the flags in
    // the matrix itself: row[0] marks its row and first[j] marks column j.
    // Those cells belong to the first row and column, so whether the first row
    // and column hold a zero of their own is saved before any marking, and
    // they are zeroed last, after the rest has read its markers.
    // split_first_mut hands out the first row and the rest, and each row's
    // marker and its other cells, as separate &mut borrows, so no index
    // reaches across.
    // Time: O(m × n)
    // Space: O(1)
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn set_zeroes_markers(matrix: &mut Vec<Vec<i32>>) {
        let first_row_has_zero = matrix[0].contains(&0);
        let first_col_has_zero = matrix.iter().any(|row| row[0] == 0);

        let (first, rest) = matrix.split_first_mut().unwrap();
        for row in rest.iter_mut() {
            let (marker, cells) = row.split_first_mut().unwrap();
            for (cell, col_marker) in cells.iter().zip(&mut first[1..]) {
                if *cell == 0 {
                    *marker = 0;
                    *col_marker = 0;
                }
            }
        }
        for row in rest.iter_mut() {
            let (marker, cells) = row.split_first_mut().unwrap();
            for (cell, &col_marker) in cells.iter_mut().zip(&first[1..]) {
                if *marker == 0 || col_marker == 0 {
                    *cell = 0;
                }
            }
        }

        if first_row_has_zero {
            first.fill(0);
        }
        if first_col_has_zero {
            for row in matrix.iter_mut() {
                row[0] = 0;
            }
        }
    }

    /**
     * 48. Rotate Image
     *
     * A clockwise quarter turn is a vertical flip and then a transpose.
     * Reversing the rows moves matrix[i][j] to [n-1-i][j], and swapping across
     * the main diagonal moves it on to [j][n-1-i], where the rotation puts it.
     * For row i, split_at_mut(i + 1) gives row i and the rows below it as
     * separate borrows, so each swap is mem::swap on two &mut cells. Go names
     * this rotateImage.
     *
     *      reverse      transpose
     *  1, 2, 3    7, 8, 9    7, 4, 1
     *  4, 5, 6    4, 5, 6    8, 5, 2
     *  7, 8, 9    1, 2, 3    9, 6, 3
     *
     * Time: O(n²)
     * Space: O(1)
     * translated from go/dsa/matrix/matrix.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn rotate(matrix: &mut Vec<Vec<i32>>) {
        matrix.reverse(); // moves the row Vecs, not their elements
        for i in 0..matrix.len() {
            let (above, below) = matrix.split_at_mut(i + 1);
            let row_i = &mut above[i];
            for (row_j, cell) in below.iter_mut().zip(&mut row_i[i + 1..]) {
                std::mem::swap(cell, &mut row_j[i]); // [i][j] with [j][i], j > i
            }
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/matrix/matrix_test.go, and checks against a
 * step-and-turn spiral for every shape up to 10 × 10, the zeroes definition on
 * random matrices up to 200 × 200, and the rotation formula up to n = 20.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type SetZeroes = fn(&mut Vec<Vec<i32>>);
    const SET_ZEROES_METHODS: [(&str, SetZeroes); 2] = [
        ("set_zeroes", Solution::set_zeroes),
        ("set_zeroes_markers", Solution::set_zeroes_markers),
    ];

    fn to_vecs<const N: usize>(rows: &[[i32; N]]) -> Vec<Vec<i32>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }

    fn rng(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    /// Cells numbered 0, 1, 2, … in row-major order, so a misplaced or
    /// repeated read shows up.
    fn distinct_matrix(m: usize, n: usize) -> Vec<Vec<i32>> {
        (0..m)
            .map(|i| (0..n).map(|j| (i * n + j) as i32).collect())
            .collect()
    }

    #[test]
    fn set_zeroes() {
        // same cases as Test_setZeroes in go/dsa/matrix/matrix_test.go
        let cases = [
            (
                to_vecs(&[[1, 1, 1], [1, 0, 1], [1, 1, 1]]),
                to_vecs(&[[1, 0, 1], [0, 0, 0], [1, 0, 1]]),
            ),
            (
                to_vecs(&[[0, 1, 2, 0], [3, 4, 5, 2], [1, 3, 1, 5]]),
                to_vecs(&[[0, 0, 0, 0], [0, 4, 5, 0], [0, 3, 1, 0]]),
            ),
            (to_vecs(&[[1, 2], [3, 4]]), to_vecs(&[[1, 2], [3, 4]])),
            (to_vecs(&[[0, 0], [0, 0]]), to_vecs(&[[0, 0], [0, 0]])),
            (to_vecs(&[[0]]), to_vecs(&[[0]])),
            (
                to_vecs(&[[0, 1, 1], [1, 1, 1], [1, 1, 1]]),
                to_vecs(&[[0, 0, 0], [0, 1, 1], [0, 1, 1]]),
            ),
        ];
        for (name, set_zeroes) in SET_ZEROES_METHODS {
            for (matrix, want) in &cases {
                let mut got = matrix.clone();
                set_zeroes(&mut got);
                assert_eq!(&got, want, "{name}: {matrix:?}");
            }
        }
    }

    /// 73's answer from the untouched input: 0 where the row or column holds a 0.
    fn zeroed_copy(matrix: &[Vec<i32>]) -> Vec<Vec<i32>> {
        let zero_row: Vec<bool> = matrix.iter().map(|row| row.contains(&0)).collect();
        let zero_col: Vec<bool> = (0..matrix[0].len())
            .map(|j| matrix.iter().any(|row| row[j] == 0))
            .collect();
        matrix
            .iter()
            .zip(&zero_row)
            .map(|(row, &zr)| {
                row.iter()
                    .zip(&zero_col)
                    .map(|(&v, &zc)| if zr || zc { 0 } else { v })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn set_zeroes_matches_definition() {
        let mut next = rng(73);
        let mut random_matrix = |m: usize, n: usize, zero_one_in: u64| -> Vec<Vec<i32>> {
            (0..m)
                .map(|_| {
                    (0..n)
                        .map(|_| {
                            if next(zero_one_in) == 0 {
                                0
                            } else {
                                1 + next(9) as i32
                            }
                        })
                        .collect()
                })
                .collect()
        };
        let mut cases: Vec<Vec<Vec<i32>>> = (0..500)
            .map(|t| random_matrix(1 + t % 6, 1 + (t / 6) % 6, 2 + (t % 6) as u64))
            .collect();
        cases.push(random_matrix(200, 200, 5000)); // LeetCode's largest, a handful of zeros
        for (name, set_zeroes) in SET_ZEROES_METHODS {
            for matrix in &cases {
                let mut got = matrix.clone();
                set_zeroes(&mut got);
                assert!(got == zeroed_copy(matrix), "{name}: {matrix:?}");
            }
        }
    }

    #[test]
    fn spiral_order() {
        // same cases as Test_spiralOrder in go/dsa/matrix/matrix_test.go
        let cases: [(Vec<Vec<i32>>, &[i32]); 6] = [
            (
                to_vecs(&[[1, 2, 3], [4, 5, 6], [7, 8, 9]]),
                &[1, 2, 3, 6, 9, 8, 7, 4, 5],
            ),
            (
                to_vecs(&[[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]]),
                &[1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7],
            ),
            (to_vecs(&[[7]]), &[7]),
            (to_vecs(&[[1, 2, 3]]), &[1, 2, 3]),
            (to_vecs(&[[1], [2], [3]]), &[1, 2, 3]),
            (to_vecs(&[[1, 2], [3, 4], [5, 6]]), &[1, 2, 4, 6, 5, 3]),
        ];
        for (matrix, want) in cases {
            assert_eq!(Solution::spiral_order(matrix.clone()), want, "{matrix:?}");
        }
    }

    /// Walks the spiral one cell at a time, turning clockwise at an edge or a
    /// visited cell.
    fn spiral_by_steps(matrix: &[Vec<i32>]) -> Vec<i32> {
        let (m, n) = (matrix.len() as i32, matrix[0].len() as i32);
        let mut seen = vec![vec![false; n as usize]; m as usize];
        let steps = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        let (mut out, mut r, mut c, mut d) = (Vec::new(), 0i32, 0i32, 0);
        while out.len() < (m * n) as usize {
            out.push(matrix[r as usize][c as usize]);
            seen[r as usize][c as usize] = true;
            let (mut nr, mut nc) = (r + steps[d].0, c + steps[d].1);
            if nr < 0 || nr >= m || nc < 0 || nc >= n || seen[nr as usize][nc as usize] {
                d = (d + 1) % 4;
                (nr, nc) = (r + steps[d].0, c + steps[d].1);
            }
            (r, c) = (nr, nc);
        }
        out
    }

    #[test]
    fn spiral_order_matches_steps() {
        for m in 1..=10 {
            // every shape up to LeetCode's 10 × 10
            for n in 1..=10 {
                let matrix = distinct_matrix(m, n);
                assert_eq!(
                    Solution::spiral_order(matrix.clone()),
                    spiral_by_steps(&matrix),
                    "{m} × {n}"
                );
            }
        }
    }

    #[test]
    fn rotate() {
        // same cases as Test_rotateImage in go/dsa/matrix/matrix_test.go
        let cases = [
            (to_vecs(&[[1]]), to_vecs(&[[1]])),
            (to_vecs(&[[1, 2], [3, 4]]), to_vecs(&[[3, 1], [4, 2]])),
            (
                to_vecs(&[[1, 2, 3], [4, 5, 6], [7, 8, 9]]),
                to_vecs(&[[7, 4, 1], [8, 5, 2], [9, 6, 3]]),
            ),
            (
                to_vecs(&[
                    [5, 1, 9, 11],
                    [2, 4, 8, 10],
                    [13, 3, 6, 7],
                    [15, 14, 12, 16],
                ]),
                to_vecs(&[
                    [15, 13, 2, 5],
                    [14, 3, 4, 1],
                    [12, 6, 8, 9],
                    [16, 7, 10, 11],
                ]),
            ),
            (
                to_vecs(&[[1, 0, 0], [0, 1, 0], [0, 0, 1]]),
                to_vecs(&[[0, 0, 1], [0, 1, 0], [1, 0, 0]]),
            ),
        ];
        for (matrix, want) in cases {
            let mut got = matrix.clone();
            Solution::rotate(&mut got);
            assert_eq!(got, want, "{matrix:?}");
        }
    }

    #[test]
    fn rotate_matches_formula() {
        for n in 1..=20 {
            // LeetCode's limit
            let matrix = distinct_matrix(n, n);
            let mut want = distinct_matrix(n, n);
            for (i, row) in matrix.iter().enumerate() {
                for (j, &value) in row.iter().enumerate() {
                    want[j][n - 1 - i] = value; // clockwise: row i becomes column n-1-i
                }
            }
            let mut got = matrix;
            Solution::rotate(&mut got);
            assert_eq!(got, want, "n = {n}");
        }
    }
}
