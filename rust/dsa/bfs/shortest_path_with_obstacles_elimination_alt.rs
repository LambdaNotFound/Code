use std::collections::HashSet;

pub struct Solution;

impl Solution {
    /**
     * 1293. Shortest Path in a Grid with Obstacles Elimination
     *
     * The same BFS, with visited as a set of states and each level as a Vec,
     * so there is no queue to pop from. It has no early exit for a large k.
     *
     * Go's file also has shortestPathTopDown. It is not translated, because
     * memoized DFS does not work here: two open cells lead to each other, so
     * the recursion never ends.
     *
     * Time: O(m * n * k) Space: O(m * n * k)
     * translated from go/dsa/bfs/shortest_path_with_obstacles_elimination_alt.go
     */
    pub fn shortest_path_alt(grid: Vec<Vec<i32>>, k: i32) -> i32 {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

        let (m, n) = (grid.len(), grid[0].len());
        let mut level = vec![(0_usize, 0_usize, k)];
        let mut visited = HashSet::from([(0, 0, k)]);
        let mut steps = 0;

        while !level.is_empty() {
            let mut next_level = Vec::new();
            for (row, col, elim) in level {
                if (row, col) == (m - 1, n - 1) {
                    return steps;
                }
                for (dr, dc) in DIRS {
                    // a step off the top or left edge wraps to usize::MAX,
                    // which the bounds check also catches
                    let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                    if r >= m || c >= n {
                        continue;
                    }
                    let elim = elim - grid[r][c]; // an obstacle costs 1
                    if elim >= 0 && visited.insert((r, c, elim)) {
                        next_level.push((r, c, elim));
                    }
                }
            }
            level = next_level;
            steps += 1;
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn shortest_path_alt() {
        let cases: &[(&[&[i32]], i32, i32)] = &[
            // same cases as Test_shortestPathAlt in
            // go/dsa/bfs/shortest_path_with_obstacles_elimination_alt_test.go
            (
                &[&[0, 0, 0], &[1, 1, 0], &[0, 0, 0], &[0, 1, 1], &[0, 0, 0]],
                1,
                6,
            ),
            (&[&[0, 1, 1], &[1, 1, 1], &[1, 0, 0]], 1, -1),
            (&[&[0]], 0, 0),
            (&[&[0, 0, 0], &[0, 0, 0], &[0, 0, 0]], 0, 4),
            (&[&[0, 1, 0], &[0, 1, 0], &[0, 0, 0]], 1, 4),
            // must go left
            (
                &[
                    &[0, 0, 0, 0, 0],
                    &[1, 1, 1, 1, 0],
                    &[0, 0, 0, 0, 0],
                    &[0, 1, 1, 1, 1],
                    &[0, 0, 0, 0, 0],
                ],
                0,
                16,
            ),
            // must go up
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
            // reaching (1,1) over an obstacle takes as many steps as going
            // around it, but column 2 needs the elimination that going around
            // keeps
            (&[&[0, 1, 1, 0], &[0, 0, 1, 0]], 1, 4),
        ];
        for &(grid, k, want) in cases {
            let rows = grid.iter().map(|row| row.to_vec()).collect();
            assert_eq!(
                Solution::shortest_path_alt(rows, k),
                want,
                "{grid:?}, k={k}"
            );
        }
    }
}
