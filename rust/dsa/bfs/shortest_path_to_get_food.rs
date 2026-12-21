//! LeetCode BFS problem: shortest path to get food

pub struct Solution;

impl Solution {
    /**
     * 1730. Shortest Path to Get Food
     *
     * '*' is where you are (exactly one cell), '#' is food, 'O' is free space
     * and 'X' is an obstacle. Moving in four directions, return the length of
     * the shortest path to any food cell, or -1 if there is none.
     *
     * BFS level by level from '*': every step costs 1, so the first food cell
     * reached is the closest one. Visited cells are marked 'X'.
     *
     * Time: O(m*n)
     * Space: O(m*n), the queue
     * translated from go/dsa/bfs/shortest_path_to_get_food.go
     */
    pub fn get_food(mut grid: Vec<Vec<char>>) -> i32 {
        let mut queue = Vec::new();
        for (r, row) in grid.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                if *cell == '*' {
                    queue.push((r, c));
                    *cell = 'X';
                }
            }
        }

        let mut steps = 0;
        while !queue.is_empty() {
            steps += 1;
            let mut next = Vec::new();
            for (r, c) in queue {
                for (dr, dc) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    // A step off the top or left edge has no usize, and one off
                    // the bottom or right has no cell.
                    let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc))
                    else {
                        continue;
                    };
                    match grid.get_mut(nr).and_then(|row| row.get_mut(nc)) {
                        None | Some('X') => {}
                        Some('#') => return steps,
                        Some(cell) => {
                            *cell = 'X';
                            next.push((nr, nc));
                        }
                    }
                }
            }
            queue = next;
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solve(rows: &[String]) -> i32 {
        Solution::get_food(rows.iter().map(|row| row.chars().collect()).collect())
    }

    #[test]
    fn get_food() {
        let cases: [(&[&str], i32); 7] = [
            (&["XXXXXX", "X*OOOX", "XOO#OX", "XXXXXX"], 3), // example 1
            (&["XXXXX", "X*XOX", "XOX#X", "XXXXX"], -1),    // example 2
            (
                // example 3, the closest of two
                &["XXXXXXXX", "X*OXO#OX", "XOOXOOXX", "XOOOO#OX", "XXXXXXXX"],
                6,
            ),
            (&["*#"], 1),
            (&["*OO"], -1),
            (&["*"], -1),
            (&["*X", "X#"], -1), // diagonals don't count
        ];
        for (rows, expected) in cases {
            let rows: Vec<String> = rows.iter().map(|row| row.to_string()).collect();
            assert_eq!(solve(&rows), expected, "{rows:?}");
        }
    }

    #[test]
    fn get_food_largest_open_grid() {
        let mut rows = vec!["O".repeat(200); 200];
        rows[0].replace_range(..1, "*");
        rows[199].replace_range(199.., "#");
        assert_eq!(solve(&rows), 398);
    }

    /// Relaxes every edge until no distance changes, with no queue.
    fn by_relaxation(rows: &[String]) -> i32 {
        const FAR: i32 = 1 << 30;
        let grid: Vec<&[u8]> = rows.iter().map(|row| row.as_bytes()).collect();
        let (m, n) = (grid.len(), grid[0].len());
        // A border of unreachable cells saves the bounds checks.
        let mut dist = vec![vec![FAR; n + 2]; m + 2];
        for r in 0..m {
            for c in 0..n {
                if grid[r][c] == b'*' {
                    dist[r + 1][c + 1] = 0;
                }
            }
        }
        let mut changed = true;
        while changed {
            changed = false;
            for r in 1..=m {
                for c in 1..=n {
                    let near = dist[r - 1][c]
                        .min(dist[r + 1][c])
                        .min(dist[r][c - 1])
                        .min(dist[r][c + 1]);
                    if grid[r - 1][c - 1] != b'X' && near + 1 < dist[r][c] {
                        dist[r][c] = near + 1;
                        changed = true;
                    }
                }
            }
        }
        let mut best = FAR;
        for r in 0..m {
            for c in 0..n {
                if grid[r][c] == b'#' {
                    best = best.min(dist[r + 1][c + 1]);
                }
            }
        }
        if best == FAR { -1 } else { best }
    }

    #[test]
    fn get_food_matches_relaxation() {
        let mut state: u64 = 1730;
        let mut below = |n: usize| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 33) % n as u64) as usize
        };
        for _ in 0..3000 {
            let (m, n) = (1 + below(6), 1 + below(6));
            let mut rows: Vec<String> = (0..m)
                .map(|_| (0..n).map(|_| char::from(b"OOOOXXX#"[below(8)])).collect())
                .collect();
            let (r, c) = (below(m), below(n));
            rows[r].replace_range(c..=c, "*");
            assert_eq!(solve(&rows), by_relaxation(&rows), "{rows:?}");
        }
    }
}
