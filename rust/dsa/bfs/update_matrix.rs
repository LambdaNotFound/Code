//! Reverse multi-source BFS
//!
//! If you run BFS forward (from each query cell toward the targets), each cell
//! needs its own BFS → O(m×n) BFS runs → O(m²×n²) total, with no shared work
//! between cells.
//!
//! If you run BFS backward (from the targets outward), one BFS starts from all
//! targets simultaneously → O(m×n) total, and all cells get answered in a
//! single pass. The wavefront reaches every cell exactly once.
//!
//! Whenever you have multiple sources and multiple queries, reverse the
//! direction so the sources become the BFS seeds. Each query cell gets
//! answered the moment the wavefront reaches it.

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 542. 01 Matrix
     *
     * a multi-source BFS approach
     *
     * Start the BFS from every zero cell. The first visit to a cell is the
     * shortest, so -1 only has to mean "not visited yet". The caller gives up
     * mat, so it is reused as the dist matrix.
     *
     * Time: O(m * n), each cell is queued once
     * Space: O(m * n) for the queue
     * translated from go/dsa/bfs/update_matrix.go
     */
    pub fn update_matrix(mat: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

        let (m, n) = (mat.len(), mat[0].len());
        let mut dist = mat;
        let mut queue = VecDeque::new();
        for (r, row) in dist.iter_mut().enumerate() {
            for (c, val) in row.iter_mut().enumerate() {
                if *val == 0 {
                    queue.push_back((r, c));
                } else {
                    *val = -1;
                }
            }
        }

        while let Some((row, col)) = queue.pop_front() {
            for (dr, dc) in DIRS {
                // a step off the top or left edge wraps to usize::MAX, which
                // the bounds check also catches
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r < m && c < n && dist[r][c] == -1 {
                    dist[r][c] = dist[row][col] + 1;
                    queue.push_back((r, c));
                }
            }
        }
        dist
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn update_matrix() {
        type Grid = &'static [&'static [i32]];
        let cases: &[(Grid, Grid)] = &[
            // same cases as Test_updateMatrix in go/dsa/bfs/update_matrix_test.go
            (
                &[&[0, 0, 0], &[0, 1, 0], &[1, 1, 1]],
                &[&[0, 0, 0], &[0, 1, 0], &[1, 2, 1]],
            ),
            (&[&[0, 0], &[0, 0]], &[&[0, 0], &[0, 0]]),
            (
                &[&[0, 1, 1], &[1, 1, 1], &[1, 1, 1]],
                &[&[0, 1, 2], &[1, 2, 3], &[2, 3, 4]],
            ),
            (&[&[0]], &[&[0]]),
            (
                &[&[0, 0, 1, 1], &[1, 1, 1, 0]],
                &[&[0, 0, 1, 1], &[1, 1, 1, 0]],
            ),
            (
                &[&[0, 1, 0], &[1, 1, 1], &[0, 1, 0]],
                &[&[0, 1, 0], &[1, 2, 1], &[0, 1, 0]],
            ),
            // the only zero is last, so the search goes up and left
            (&[&[1, 1], &[1, 0]], &[&[2, 1], &[1, 0]]),
        ];
        for &(mat, want) in cases {
            let mat = mat.iter().map(|row| row.to_vec()).collect();
            assert_eq!(Solution::update_matrix(mat), want);
        }
    }
}
