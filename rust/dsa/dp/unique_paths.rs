//! LeetCode DP problems: unique paths and minimum path sum

pub struct Solution;

impl Solution {
    /**
     * 62. Unique Paths
     *
     * The robot tries to move to the bottom-right corner (i.e., grid[m - 1][n - 1]).
     *
     * DynamicProgramming, Time: O(m x n), Space: O(m x n) => O(n)
     *     dp[i, j] stores the steps to reach [i, j]:
     *
     *     dp[i, j] = dp[i-1][j] + dp[i][j-1]
     *
     * One row is enough: before dp[j] += dp[j-1], dp[j] still holds the cell
     * above and dp[j-1] already holds the cell to the left. LeetCode keeps the
     * answer at most 2 × 10⁹, and every entry is at most the answer, so i32 fits.
     * translated from go/dsa/dp/unique_paths.go
     */
    pub fn unique_paths(m: i32, n: i32) -> i32 {
        let mut dp = vec![1; n as usize];
        for _ in 1..m {
            for j in 1..n as usize {
                dp[j] += dp[j - 1];
            }
        }
        dp[n as usize - 1]
    }

    // unique_paths_2d: the full table, before folding it onto one row. The
    // first row and column have one path each.
    // Time: O(m × n)
    // Space: O(m × n)
    pub fn unique_paths_2d(m: i32, n: i32) -> i32 {
        let (m, n) = (m as usize, n as usize);
        let mut ways = vec![vec![1; n]; m];
        for r in 1..m {
            for c in 1..n {
                ways[r][c] = ways[r - 1][c] + ways[r][c - 1];
            }
        }
        ways[m - 1][n - 1]
    }

    /**
     * 64. Minimum Path Sum
     *
     * Given an m x n grid filled with non-negative numbers, find a path from top
     * left to bottom right which minimizes the sum of all numbers along its path.
     * You can only move either down or right.
     *
     * dp[j] is the cheapest path to cell (i, j) of the current row: the cheaper
     * of the cell above (dp[j] before it is overwritten) and the cell to the left
     * (dp[j-1]), plus the cell itself.
     *
     * Time: O(m × n)
     * Space: O(n)
     *
     * Follow-ups:
     * "What if the robot can also move diagonally?" — min_path_sum_diagonally below
     * "What if we want max candies with K obstacles we can break?" — see
     *   LeetCode 1293: Shortest Path in a Grid with Obstacles Elimination
     * "What if the grid contains negative numbers?"
     * translated from go/dsa/dp/unique_paths.go
     */
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        let mut dp = grid[0].clone();
        for col in 1..dp.len() {
            dp[col] += dp[col - 1];
        }
        for row in &grid[1..] {
            dp[0] += row[0];
            for j in 1..dp.len() {
                dp[j] = dp[j - 1].min(dp[j]) + row[j];
            }
        }
        dp[dp.len() - 1]
    }

    // min_path_sum_naive: plain recursion from the top left, trying right and
    // down at every cell. It walks every path, C(m+n-2, m-1) of them, so it is
    // exponential: for comparison only.
    // Time: O(2^(m+n))
    // Space: O(m + n) for the recursion
    pub fn min_path_sum_naive(grid: Vec<Vec<i32>>) -> i32 {
        fn cheapest(grid: &[Vec<i32>], r: usize, c: usize) -> i32 {
            let (m, n) = (grid.len(), grid[0].len());
            let onward = match (r + 1 < m, c + 1 < n) {
                (false, false) => 0, // the bottom-right cell
                (true, false) => cheapest(grid, r + 1, c),
                (false, true) => cheapest(grid, r, c + 1),
                (true, true) => cheapest(grid, r + 1, c).min(cheapest(grid, r, c + 1)),
            };
            grid[r][c] + onward
        }
        cheapest(&grid, 0, 0)
    }

    // min_path_sum_bottom_up: the same table, kept in the grid itself. Go
    // writes into the caller's grid; Rust takes the grid by value, so the
    // caller's copy is untouched, and no extra row is needed.
    // Time: O(m × n)
    // Space: O(1) beyond the grid it owns
    pub fn min_path_sum_bottom_up(mut grid: Vec<Vec<i32>>) -> i32 {
        let (m, n) = (grid.len(), grid[0].len());
        for i in 0..m {
            for j in 0..n {
                grid[i][j] += match (i, j) {
                    (0, 0) => 0,
                    (0, _) => grid[i][j - 1],
                    (_, 0) => grid[i - 1][j],
                    _ => grid[i - 1][j].min(grid[i][j - 1]),
                };
            }
        }
        grid[m - 1][n - 1]
    }

    // min_path_sum_diagonally: the follow-up where the robot may also step
    // diagonally down and right, so it is not an answer to 64. The cell up and
    // to the left is the row above's dp[j-1], saved before the left cell
    // overwrites it.
    // Time: O(m × n)
    // Space: O(n)
    pub fn min_path_sum_diagonally(grid: Vec<Vec<i32>>) -> i32 {
        let mut dp = grid[0].clone();
        for col in 1..dp.len() {
            dp[col] += dp[col - 1];
        }
        for row in &grid[1..] {
            let mut prev_diag = dp[0];
            dp[0] += row[0];
            for j in 1..dp.len() {
                let above = dp[j]; // the row above, the next cell's diagonal
                dp[j] = above.min(dp[j - 1]).min(prev_diag) + row[j];
                prev_diag = above;
            }
        }
        dp[dp.len() - 1]
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/unique_paths_test.go, run on every version,
 * plus binomial and cross-version checks and LeetCode's largest grid.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Grid = Vec<Vec<i32>>;
    type Paths = fn(i32, i32) -> i32;
    type MinSum = fn(Grid) -> i32;

    const PATHS: [(&str, Paths); 2] = [
        ("1d", Solution::unique_paths),
        ("2d", Solution::unique_paths_2d),
    ];
    const MIN_SUM: [(&str, MinSum); 3] = [
        ("rolling", Solution::min_path_sum),
        ("naive", Solution::min_path_sum_naive),
        ("in_place", Solution::min_path_sum_bottom_up),
    ];

    fn grid_of(rows: &[&[i32]]) -> Grid {
        rows.iter().map(|row| row.to_vec()).collect()
    }

    #[test]
    fn unique_paths() {
        // same cases as Test_uniquePaths in go/dsa/dp/unique_paths_test.go
        let cases = [
            (3, 7, 28),
            (3, 2, 3),
            (1, 5, 1),
            (5, 1, 1),
            (1, 1, 1),
            (2, 2, 2),
            (3, 3, 6),
            (7, 3, 28),
        ];
        for (name, paths) in PATHS {
            for (m, n, want) in cases {
                assert_eq!(paths(m, n), want, "{name}: {m}x{n}");
            }
        }
    }

    #[test]
    fn unique_paths_matches_binomial() {
        // a path is m-1 downs among m+n-2 moves: C(m+n-2, m-1)
        fn binomial(n: u64, k: u64) -> u64 {
            (1..=k).fold(1, |acc, i| acc * (n - k + i) / i) // whole at every step
        }
        for m in 1..=17 {
            for n in 1..=17 {
                let want = binomial(m + n - 2, m - 1) as i32;
                for (name, paths) in PATHS {
                    assert_eq!(paths(m as i32, n as i32), want, "{name}: {m}x{n}");
                }
            }
        }
        assert_eq!(Solution::unique_paths(23, 12), 193_536_720); // C(33, 11)
    }

    #[test]
    fn min_path_sum() {
        // same cases as Test_minPathSum in go/dsa/dp/unique_paths_test.go
        let cases: [(&[&[i32]], i32); 6] = [
            (&[&[1, 3, 1], &[1, 5, 1], &[4, 2, 1]], 7),
            (&[&[1, 2, 3], &[4, 5, 6]], 12),
            (&[&[5]], 5),
            (&[&[1, 2, 3]], 6),
            (&[&[1], &[2], &[3]], 6),
            (&[&[0, 0], &[0, 0]], 0),
        ];
        for (name, min_sum) in MIN_SUM {
            for (rows, want) in cases {
                assert_eq!(min_sum(grid_of(rows)), want, "{name}: {rows:?}");
            }
        }
    }

    #[test]
    fn min_path_sum_diagonally() {
        // same cases as Test_minPathSumDiagonally in go/dsa/dp/unique_paths_test.go
        let cases: [(&[&[i32]], i32); 6] = [
            (&[&[1, 3, 1], &[1, 5, 1], &[4, 2, 1]], 5),
            (&[&[1, 2, 3], &[4, 5, 6]], 9),
            (&[&[5]], 5),
            (&[&[1, 2, 3]], 6),
            (&[&[1], &[2], &[3]], 6),
            (&[&[0, 0], &[0, 0]], 0),
        ];
        for (rows, want) in cases {
            assert_eq!(
                Solution::min_path_sum_diagonally(grid_of(rows)),
                want,
                "{rows:?}"
            );
        }
    }

    #[test]
    fn min_path_sum_versions_agree() {
        let mut state: u64 = 64;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let (m, n) = (1 + next(6), 1 + next(6));
            let grid: Grid = (0..m)
                .map(|_| (0..n).map(|_| next(10) as i32).collect())
                .collect();
            let want = Solution::min_path_sum_naive(grid.clone());
            for (name, min_sum) in MIN_SUM {
                assert_eq!(min_sum(grid.clone()), want, "{name}: {grid:?}");
            }
            assert!(
                Solution::min_path_sum_diagonally(grid.clone()) <= want,
                "diagonal steps only help: {grid:?}"
            );
        }
    }

    #[test]
    fn min_path_sum_largest_grid() {
        // LeetCode's largest grid, 200 × 200
        assert_eq!(Solution::min_path_sum(vec![vec![1; 200]; 200]), 399); // every path visits 399 cells
        let grid: Grid = (0..200)
            .map(|i| (0..200).map(|j| (i * 7 + j * 13) % 201).collect())
            .collect();
        assert_eq!(
            Solution::min_path_sum_bottom_up(grid.clone()),
            Solution::min_path_sum(grid)
        );
    }
}
