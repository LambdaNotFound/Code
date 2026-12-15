//! LeetCode 329. Longest Increasing Path in a Matrix, by Kahn's algorithm
//! and by DFS with a memo

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 329. Longest Increasing Path in a Matrix
     *
     * Return the length of the longest strictly increasing path in matrix,
     * moving up, down, left or right.
     *
     * 1. BFS w/ in-degrees (Kahn’s algo)
     * 2. DFS + memo: dp[curr] = max(dp[curr], dp[neighbor] + 1)
     *
     * Point every cell at its larger neighbours, which gives a DAG, and peel
     * it with Kahn's algorithm, one BFS layer at a time from the cells with
     * no smaller neighbour. A cell enters the queue only after every smaller
     * neighbour has left it, so the number of layers is the number of cells
     * on the longest path.
     *
     * Time: O(m·n)
     * Space: O(m·n)
     * translated from go/dsa/topological_sort/longest_increasing_path.go
     */
    pub fn longest_increasing_path(matrix: Vec<Vec<i32>>) -> i32 {
        let (m, n, matrix) = (matrix.len(), matrix[0].len(), &matrix);
        // the larger neighbours of (r, c)
        let larger = |r: usize, c: usize| {
            [(1, 0), (0, 1), (-1, 0), (0, -1)]
                .into_iter()
                .filter_map(move |(dr, dc)| {
                    Some((r.checked_add_signed(dr)?, c.checked_add_signed(dc)?))
                })
                .filter(move |&(row, col)| row < m && col < n && matrix[row][col] > matrix[r][c])
        };

        let mut indegree = vec![vec![0; n]; m];
        for r in 0..m {
            for c in 0..n {
                for (row, col) in larger(r, c) {
                    indegree[row][col] += 1;
                }
            }
        }

        let mut queue: VecDeque<(usize, usize)> = (0..m)
            .flat_map(|r| (0..n).map(move |c| (r, c)))
            .filter(|&(r, c)| indegree[r][c] == 0)
            .collect();
        let mut level = 0;
        while !queue.is_empty() {
            for _ in 0..queue.len() {
                let (r, c) = queue.pop_front().unwrap();
                for (row, col) in larger(r, c) {
                    indegree[row][col] -= 1;
                    if indegree[row][col] == 0 {
                        queue.push_back((row, col));
                    }
                }
            }
            level += 1;
        }

        level
    }

    // longest_increasing_path_memoization: dfs(cell) is 1 plus the longest
    // path from any larger neighbour, memoized so each cell is solved once.
    // The recursion can be as deep as the longest path: m·n = 40,000 calls
    // when the path runs in the order dfs tries neighbours, more than a
    // 2 MiB test thread's stack holds. So longest_increasing_path above is
    // the one to submit, and the tests stop at 2000 calls deep.
    //
    // Time: O(m·n)
    // Space: O(m·n)
    pub fn longest_increasing_path_memoization(matrix: Vec<Vec<i32>>) -> i32 {
        fn dfs(row: usize, col: usize, matrix: &[Vec<i32>], memo: &mut [Vec<i32>]) -> i32 {
            if memo[row][col] != 0 {
                return memo[row][col];
            }
            let (m, n) = (matrix.len(), matrix[0].len());
            let mut max_len = 1;
            for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let (Some(next_row), Some(next_col)) =
                    (row.checked_add_signed(dr), col.checked_add_signed(dc))
                else {
                    continue;
                };
                if next_row < m && next_col < n && matrix[next_row][next_col] > matrix[row][col] {
                    max_len = max_len.max(1 + dfs(next_row, next_col, matrix, memo));
                }
            }
            memo[row][col] = max_len;
            max_len
        }

        let (m, n) = (matrix.len(), matrix[0].len());
        let mut memo = vec![vec![0; n]; m];
        let mut longest = 0;
        for i in 0..m {
            for j in 0..n {
                longest = longest.max(dfs(i, j, &matrix, &mut memo));
            }
        }
        longest
    }
}

/**
 * Tests: the Go cases for both versions, an exhaustive search on small
 * grids, and LeetCode's largest grids (the memo version only to 2000
 * calls deep).
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::topological_sort::topological_sort::tests::Rng;

    type Solve = fn(Vec<Vec<i32>>) -> i32;
    const METHODS: [(&str, Solve); 2] = [
        ("longest_increasing_path", Solution::longest_increasing_path),
        (
            "longest_increasing_path_memoization",
            Solution::longest_increasing_path_memoization,
        ),
    ];

    /// Tries every strictly increasing path from every cell, with no memo.
    /// Exponential, so only for small grids.
    fn longest_increasing_path_brute(matrix: &[Vec<i32>]) -> i32 {
        fn walk(r: usize, c: usize, matrix: &[Vec<i32>]) -> i32 {
            let mut best = 1;
            for (nr, nc) in [
                (r + 1, c),
                (r.wrapping_sub(1), c),
                (r, c + 1),
                (r, c.wrapping_sub(1)),
            ] {
                if nr < matrix.len() && nc < matrix[0].len() && matrix[nr][nc] > matrix[r][c] {
                    best = best.max(1 + walk(nr, nc, matrix));
                }
            }
            best
        }
        let cells = (0..matrix.len()).flat_map(|r| (0..matrix[0].len()).map(move |c| (r, c)));
        cells.map(|(r, c)| walk(r, c, matrix)).max().unwrap()
    }

    /// Numbers the cells along a snake, row by row, turning at each end:
    /// one increasing path through all m·n cells.
    fn snake(m: usize, n: usize) -> Vec<Vec<i32>> {
        (0..m)
            .map(|i| {
                (0..n)
                    .map(|j| (i * n + if i % 2 == 0 { j } else { n - 1 - j }) as i32)
                    .collect()
            })
            .collect()
    }

    /// Numbers the cells along one path: row 0 left to right, down the last
    /// column, back along the bottom row, then a snake up through the rest.
    /// From each cell the next one is the first larger neighbour in the
    /// order the memo version tries (right, down, left, up), so its
    /// recursion follows the whole path: m·n calls deep.
    fn deep_path(m: usize, n: usize) -> Vec<Vec<i32>> {
        let mut cells: Vec<(usize, usize)> = (0..n).map(|j| (0, j)).collect();
        cells.extend((1..m).map(|i| (i, n - 1)));
        cells.extend((0..n - 1).rev().map(|j| (m - 1, j)));
        for (k, i) in (1..m - 1).rev().enumerate() {
            if k % 2 == 0 {
                cells.extend((0..n - 1).map(|j| (i, j)));
            } else {
                cells.extend((0..n - 1).rev().map(|j| (i, j)));
            }
        }
        let mut matrix = vec![vec![-1; n]; m];
        for (v, &(i, j)) in cells.iter().enumerate() {
            matrix[i][j] = v as i32;
        }
        assert!(
            matrix.iter().flatten().all(|&v| v >= 0),
            "deep_path missed a cell"
        );
        matrix
    }

    #[test]
    fn longest_increasing_path() {
        // same cases as Test_longestIncreasingPath in go/dsa/topological_sort/longest_increasing_path_test.go
        let cases: &[(&[&[i32]], i32)] = &[
            (&[&[9, 9, 4], &[6, 6, 8], &[2, 1, 1]], 4),
            (&[&[3, 4, 5], &[3, 2, 6], &[2, 2, 1]], 4),
            (&[&[1]], 1),
            (&[&[7, 7], &[7, 7]], 1), // strictly increasing: equal cells don't chain
            (&[&[1, 2, 3, 2, 1]], 3),
            (&[&[5], &[4], &[3], &[4]], 3),
            (&[&[0, i32::MAX]], 2),
            // the path turns corners: 1 2 3 4 5 6 7 8 9 spirals in
            (&[&[1, 2, 3], &[8, 9, 4], &[7, 6, 5]], 9),
        ];
        for (name, solve) in METHODS {
            for &(rows, want) in cases {
                let matrix: Vec<Vec<i32>> = rows.iter().map(|r| r.to_vec()).collect();
                assert_eq!(solve(matrix), want, "{name} {rows:?}");
            }
        }
    }

    #[test]
    fn longest_increasing_path_matches_brute() {
        let mut rng = Rng(0x6A09_E667_F3BC_C909);
        for _ in 0..3000 {
            let (rows, cols, top) = (rng.between(1, 4), rng.between(1, 4), rng.between(0, 19));
            let matrix: Vec<Vec<i32>> = (0..rows)
                .map(|_| (0..cols).map(|_| rng.between(0, top) as i32).collect())
                .collect();
            let want = longest_increasing_path_brute(&matrix);
            for (name, solve) in METHODS {
                assert_eq!(solve(matrix.clone()), want, "{name} {matrix:?}");
            }
        }
    }

    #[test]
    fn longest_increasing_path_large_inputs() {
        let (m, n) = (200, 200); // LeetCode's limits
        assert_eq!(
            Solution::longest_increasing_path(snake(m, n)),
            (m * n) as i32
        );
        assert_eq!(
            Solution::longest_increasing_path(deep_path(m, n)),
            (m * n) as i32
        );
        // value i + j: every step right or down climbs, so m + n - 1 cells
        let diagonal: Vec<Vec<i32>> = (0..m)
            .map(|i| (0..n).map(|j| (i + j) as i32).collect())
            .collect();
        assert_eq!(
            Solution::longest_increasing_path(diagonal),
            (m + n - 1) as i32
        );
        assert_eq!(
            Solution::longest_increasing_path(vec![vec![i32::MAX; n]; m]),
            1
        );

        // the memo version's recursion follows deep_path to the end: 2000
        // calls deep here, about half of what a 2 MiB debug test thread
        // holds (it overflowed between 3500 and 4000 when measured)
        assert_eq!(
            Solution::longest_increasing_path_memoization(deep_path(40, 50)),
            2000
        );
        let mut rng = Rng(0xBB67_AE85_84CA_A73B);
        let random: Vec<Vec<i32>> = (0..m)
            .map(|_| {
                (0..n)
                    .map(|_| rng.between(0, i32::MAX as i64) as i32)
                    .collect()
            })
            .collect();
        assert_eq!(
            Solution::longest_increasing_path_memoization(random.clone()),
            Solution::longest_increasing_path(random)
        );
    }
}
