use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 1293. Shortest Path in a Grid with Obstacles Elimination
     *
     * BFS state (row, col, eliminations remaining)
     *
     * The same cell with a different number of eliminations left is a
     * different state, so visited is 3D: visited[row][col][elim]. Stepping
     * onto an obstacle costs one elimination, and grid[r][c] is exactly that
     * cost (0 or 1). checked_sub returns None when there are none left.
     *
     * Time: O(m * n * k) Space: O(m * n * k)
     * translated from go/dsa/bfs/shortest_path_with_obstacles_elimination.go
     */
    pub fn shortest_path(grid: Vec<Vec<i32>>, k: i32) -> i32 {
        const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

        let (m, n, k) = (grid.len(), grid[0].len(), k as usize);

        // optimization: k is enough to clear every obstacle on a shortest path
        if k >= m + n - 2 {
            return (m + n - 2) as i32;
        }

        let mut visited = vec![vec![vec![false; k + 1]; n]; m];
        visited[0][0][k] = true;
        let mut queue = VecDeque::from([(0_usize, 0_usize, k, 0)]);

        while let Some((row, col, elim, steps)) = queue.pop_front() {
            for (dr, dc) in DIRS {
                // a step off the top or left edge wraps to usize::MAX, which
                // the bounds check also catches
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r >= m || c >= n {
                    continue;
                }
                if (r, c) == (m - 1, n - 1) {
                    return steps + 1;
                }
                let Some(elim) = elim.checked_sub(grid[r][c] as usize) else {
                    continue;
                };
                if !visited[r][c][elim] {
                    visited[r][c][elim] = true;
                    queue.push_back((r, c, elim, steps + 1));
                }
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn shortest_path() {
        // Two walls force a path along each row in turn, right, left, then right.
        const ZIGZAG: &[&[i32]] = &[
            &[0, 0, 0, 0, 0],
            &[1, 1, 1, 1, 0],
            &[0, 0, 0, 0, 0],
            &[0, 1, 1, 1, 1],
            &[0, 0, 0, 0, 0],
        ];
        const BLOCKED_CORNER: &[&[i32]] =
            &[&[0, 1, 0, 0], &[1, 1, 0, 0], &[0, 0, 0, 0], &[0, 0, 0, 0]];
        let cases: &[(&[&[i32]], i32, i32)] = &[
            // same cases as Test_shortestPath in
            // go/dsa/bfs/shortest_path_with_obstacles_elimination_test.go
            (
                &[&[0, 0, 0], &[1, 1, 0], &[0, 0, 0], &[0, 1, 1], &[0, 0, 0]],
                1,
                6,
            ),
            (&[&[0, 1, 1], &[1, 1, 1], &[1, 0, 0]], 1, -1),
            (&[&[0]], 0, 0),
            (&[&[0, 0, 0], &[0, 0, 0], &[0, 0, 0]], 0, 4),
            (&[&[0, 0], &[0, 0]], 0, 2),
            (&[&[0, 1], &[1, 0]], 0, -1),
            (&[&[0, 1], &[1, 0]], 1, 2),
            // k >= m + n - 2: the early exit
            (&[&[0, 1, 1], &[1, 1, 1], &[1, 1, 0]], 4, 4),
            // one row, then one column
            (&[&[0, 1, 0, 0, 0]], 0, -1),
            (&[&[0, 1, 0, 0, 0]], 1, 4),
            (&[&[0], &[1], &[0], &[0], &[0]], 0, -1),
            (&[&[0], &[1], &[0], &[0], &[0]], 1, 4),
            // exactly one elimination is needed
            (&[&[0, 1, 0], &[1, 1, 0], &[0, 0, 0]], 0, -1),
            (&[&[0, 1, 0], &[1, 1, 0], &[0, 0, 0]], 1, 4),
            (BLOCKED_CORNER, 1, 6),
            (BLOCKED_CORNER, 2, 6),
            (ZIGZAG, 0, 16),
            // vertical walls: must go up
            (
                &[
                    &[0, 1, 0, 0, 0],
                    &[0, 1, 0, 1, 0],
                    &[0, 1, 0, 1, 0],
                    &[0, 1, 0, 1, 0],
                    &[0, 0, 0, 1, 0],
                ],
                0,
                16,
            ),
            (ZIGZAG, 1, 8),
            // reaching (1,1) over an obstacle takes as many steps as going
            // around it, but column 2 needs the elimination that going around
            // keeps
            (&[&[0, 1, 1, 0], &[0, 0, 1, 0]], 1, 4),
        ];
        for &(grid, k, want) in cases {
            let rows = grid.iter().map(|row| row.to_vec()).collect();
            assert_eq!(Solution::shortest_path(rows, k), want, "{grid:?}, k={k}");
        }
    }
}
