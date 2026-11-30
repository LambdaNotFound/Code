use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 994. Rotting Oranges
     *
     * 0 representing an empty cell,
     * 1 representing a fresh orange, or
     * 2 representing a rotten orange.
     *
     * Multi-source BFS: every rotten orange starts in the queue, and each
     * level is one minute.
     *
     * Time: O(m * n) Space: O(m * n)
     * translated from go/dsa/bfs/bfs.go
     */
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        const FRESH: i32 = 1;
        const ROTTEN: i32 = 2;
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (-1, 0), (0, -1)];

        let (m, n) = (grid.len(), grid[0].len());
        let mut queue: VecDeque<(usize, usize)> = (0..m)
            .flat_map(|r| (0..n).map(move |c| (r, c)))
            .filter(|&(r, c)| grid[r][c] == ROTTEN)
            .collect();
        let mut minutes = 0;

        while !queue.is_empty() {
            for _ in 0..queue.len() {
                let Some((row, col)) = queue.pop_front() else {
                    break;
                };
                for (dr, dc) in DIRS {
                    // a step off the top or left edge wraps to usize::MAX,
                    // which the bounds check also catches
                    let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                    if r < m && c < n && grid[r][c] == FRESH {
                        grid[r][c] = ROTTEN; // also marks it visited
                        queue.push_back((r, c));
                    }
                }
            }
            if !queue.is_empty() {
                minutes += 1; // the last level rots nothing, so it takes no time
            }
        }

        if grid.iter().flatten().any(|&cell| cell == FRESH) {
            -1
        } else {
            minutes
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn oranges_rotting() {
        let cases = [
            // same cases as Test_orangesRotting in go/dsa/bfs/bfs_test.go
            (vec![vec![2, 1, 1], vec![1, 1, 0], vec![0, 1, 1]], 4),
            (vec![vec![2, 1, 1], vec![0, 1, 1], vec![1, 0, 1]], -1),
            (vec![vec![2, 1]], 1),
            (vec![vec![1, 0, 2]], -1),
            (vec![vec![1]], -1),
            (vec![vec![0, 2]], 0),          // no fresh oranges
            (vec![vec![2, 1, 1, 1, 2]], 2), // two sources
            (vec![vec![0]], 0),             // no oranges at all
        ];
        for (grid, want) in cases {
            assert_eq!(Solution::oranges_rotting(grid.clone()), want, "{grid:?}");
        }
    }
}
