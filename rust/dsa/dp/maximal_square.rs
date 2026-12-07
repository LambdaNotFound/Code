//! LeetCode DP problems: maximal square

pub struct Solution;

impl Solution {
    /**
     * 221. Maximal Square
     *
     * Given an m x n binary matrix filled with 0's and 1's, find the largest square containing only 1's and return its area.
     *
     * dp[r][c] is the side of the largest all-1 square whose bottom-right corner
     * is cell (r-1, c-1): one more than the smallest of the squares ending above,
     * to the left and diagonally above-left. The extra row and column of zeros
     * stand in for the edges.
     *
     * Time: O(m × n)
     * Space: O(m × n)
     * translated from go/dsa/dp/maximal_square.go
     */
    pub fn maximal_square(matrix: Vec<Vec<char>>) -> i32 {
        let (m, n) = (matrix.len(), matrix[0].len());
        let mut dp = vec![vec![0; n + 1]; m + 1];
        let mut side = 0;
        for r in 1..=m {
            for c in 1..=n {
                if matrix[r - 1][c - 1] == '1' {
                    dp[r][c] = 1 + dp[r - 1][c].min(dp[r - 1][c - 1]).min(dp[r][c - 1]);
                    side = side.max(dp[r][c]);
                }
            }
        }
        side * side
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/maximal_square_test.go, a brute-force
 * check, and LeetCode's largest matrix.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn matrix_of(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }

    #[test]
    fn maximal_square() {
        // same cases as Test_maximalSquare in go/dsa/dp/maximal_square_test.go
        let cases: [(&[&str], i32); 8] = [
            (&["10100", "10111", "11111", "10010"], 4),
            (&["01", "10"], 1),
            (&["0"], 0),
            (&["1"], 1),
            (&["111", "111", "111"], 9),
            (&["1111"], 1),
            (&["1", "1", "1", "1"], 1),
            (&["110", "110", "000"], 4),
        ];
        for (rows, want) in cases {
            assert_eq!(Solution::maximal_square(matrix_of(rows)), want, "{rows:?}");
        }
    }

    #[test]
    fn maximal_square_matches_brute_force() {
        let mut state: u64 = 221;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let (m, n) = (1 + next(6) as usize, 1 + next(6) as usize);
            let matrix: Vec<Vec<char>> = (0..m)
                .map(|_| {
                    (0..n)
                        .map(|_| if next(3) == 0 { '0' } else { '1' })
                        .collect()
                })
                .collect();
            let mut side = 0;
            for r in 0..m {
                for c in 0..n {
                    for k in 1..=(m - r).min(n - c) {
                        let all_ones = (r..r + k).all(|i| (c..c + k).all(|j| matrix[i][j] == '1'));
                        if all_ones {
                            side = side.max(k as i32);
                        }
                    }
                }
            }
            assert_eq!(
                Solution::maximal_square(matrix.clone()),
                side * side,
                "{matrix:?}"
            );
        }
    }

    #[test]
    fn maximal_square_largest_input() {
        // LeetCode's largest matrix, 300 × 300, all 1s but one corner
        let mut matrix = vec![vec!['1'; 300]; 300];
        matrix[0][0] = '0';
        assert_eq!(Solution::maximal_square(matrix), 299 * 299);
    }
}
