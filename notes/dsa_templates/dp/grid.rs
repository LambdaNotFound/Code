//! Grid DP: dp\[r\]\[c\] from the cell above and the cell to the left.
//! Row-major order computes both first, and one row suffices: row\[c\] still
//! holds the cell above until overwritten, and row\[c-1\] already holds the
//! cell to the left.

/// Right/down paths avoiding cells marked 1. 63, 62.
pub fn unique_paths_with_obstacles(grid: &[Vec<i32>]) -> u64 {
    let mut row = vec![0u64; grid[0].len()];
    row[0] = 1;
    for cells in grid {
        for (c, &cell) in cells.iter().enumerate() {
            if cell == 1 {
                row[c] = 0; // SLOT: blocked cells
            } else if c > 0 {
                row[c] += row[c - 1]; // above (old row[c]) + left
            }
        }
    }
    row[row.len() - 1]
}

/// Smallest right/down path sum; `None` marks cells not reached yet. 64, 120, 931.
pub fn min_path_sum(grid: &[Vec<i32>]) -> i32 {
    let mut row: Vec<Option<i32>> = vec![None; grid[0].len()];
    row[0] = Some(0); // a virtual 0 above the start
    for cells in grid {
        for (c, &v) in cells.iter().enumerate() {
            let left = if c > 0 { row[c - 1] } else { None };
            let best = match (row[c], left) {
                (Some(a), Some(b)) => a.min(b), // SLOT: the combine
                (a, b) => a
                    .or(b)
                    .expect("every cell is reachable from above or the left"),
            };
            row[c] = Some(v + best);
        }
    }
    row[row.len() - 1].expect("the grid is non-empty")
}

/// Largest square of '1's: side = 1 + min(up, left, up-left). 221, 1277.
pub fn maximal_square(matrix: &[Vec<char>]) -> usize {
    let mut row = vec![0; matrix[0].len() + 1]; // row[c+1] is dp[.][c]
    let mut best = 0;
    for cells in matrix {
        let mut diag = 0;
        for (c, &ch) in cells.iter().enumerate() {
            let up = row[c + 1];
            row[c + 1] = if ch == '1' {
                1 + up.min(row[c]).min(diag)
            } else {
                0
            };
            best = best.max(row[c + 1]);
            diag = up;
        }
    }
    best * best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn paths() {
        assert_eq!(
            unique_paths_with_obstacles(&[vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]]),
            2
        );
        assert_eq!(unique_paths_with_obstacles(&[vec![0, 1], vec![0, 0]]), 1);
        assert_eq!(unique_paths_with_obstacles(&[vec![1]]), 0);
        assert_eq!(
            min_path_sum(&[vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]]),
            7
        );
        assert_eq!(min_path_sum(&[vec![1, 2, 3], vec![4, 5, 6]]), 12);
    }

    #[test]
    fn squares() {
        assert_eq!(
            maximal_square(&chars(&["10100", "10111", "11111", "10010"])),
            4
        );
        assert_eq!(maximal_square(&chars(&["01", "10"])), 1);
        assert_eq!(maximal_square(&chars(&["0"])), 0);
    }
}
