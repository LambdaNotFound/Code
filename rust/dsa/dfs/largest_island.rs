//! LeetCode DFS problems: making a large island

pub struct Solution;

impl Solution {
    /**
     * 827. Making A Large Island
     *
     * Pass 1 labels every island with its own id and records its size. Pass 2
     * tries flipping each water cell: the new island is the cell plus the sizes
     * of the distinct islands around it. With no water to flip, pass 1's single
     * island of n² cells is the answer.
     *
     * Ids run 2, 3, 4, ..., so the sizes sit in a Vec at id - 2 where Go uses
     * a map. A water cell has at most four neighbors, so a four-slot array
     * stands in for Go's per-cell `seen` map. Islands reach 500 × 500 cells,
     * so the flood fill keeps its own stack.
     *
     * Time: O(n²)
     * Space: O(n²) for the stack and the island sizes
     * translated from go/dsa/dfs/largest_island.go
     */
    pub fn largest_island(mut grid: Vec<Vec<i32>>) -> i32 {
        const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
        let n = grid.len();
        // a step off the top or left edge wraps to usize::MAX, so r < n catches it too
        let neighbors = move |row: usize, col: usize| {
            DIRS.into_iter()
                .map(move |(dr, dc)| (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc)))
                .filter(move |&(r, c)| r < n && c < n)
        };

        // Pass 1: label each island with a unique id (>= 2) and record its size.
        // Overwriting the 1 with the id doubles as the visited marker.
        let mut island_size: Vec<usize> = Vec::new();
        for row in 0..n {
            for col in 0..n {
                if grid[row][col] != 1 {
                    continue;
                }
                let id = island_size.len() as i32 + 2;
                grid[row][col] = id;
                let (mut stack, mut size) = (vec![(row, col)], 0);
                while let Some((r, c)) = stack.pop() {
                    size += 1;
                    for (nr, nc) in neighbors(r, c) {
                        if grid[nr][nc] == 1 {
                            grid[nr][nc] = id;
                            stack.push((nr, nc));
                        }
                    }
                }
                island_size.push(size);
            }
        }
        let mut best = island_size.iter().copied().max().unwrap_or(0);

        // Pass 2: flipping a water cell fuses all DISTINCT islands around it.
        // `seen` dedupes an island that touches this cell from two sides.
        for row in 0..n {
            for col in 0..n {
                if grid[row][col] != 0 {
                    continue;
                }
                let (mut seen, mut seen_len) = ([0; 4], 0);
                let mut merged = 1; // the flipped cell itself
                for (r, c) in neighbors(row, col) {
                    let id = grid[r][c];
                    if id >= 2 && !seen[..seen_len].contains(&id) {
                        seen[seen_len] = id;
                        seen_len += 1;
                        merged += island_size[id as usize - 2];
                    }
                }
                best = best.max(merged);
            }
        }
        best as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/dfs/largest_island_test.go, plus grids at
 * LeetCode's largest size and a check against flipping each cell by brute force.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_island() {
        // same cases as Test_largestIsland in go/dsa/dfs/largest_island_test.go
        let cases: [(&str, Vec<Vec<i32>>, i32); 10] = [
            (
                "single zero flip connects two islands",
                vec![vec![1, 0], vec![0, 1]],
                3,
            ),
            (
                "no zero — entire grid is one island",
                vec![vec![1, 1], vec![1, 1]],
                4,
            ),
            ("all zeros — flip one cell", vec![vec![0, 0], vec![0, 0]], 1),
            (
                "flip fuses four distinct islands",
                vec![vec![1, 0, 1], vec![0, 0, 0], vec![1, 0, 1]],
                3,
            ),
            (
                "flip merges two large islands",
                vec![
                    vec![1, 1, 0, 1, 1],
                    vec![1, 1, 0, 1, 1],
                    vec![0, 0, 0, 0, 0],
                    vec![0, 0, 0, 0, 0],
                    vec![0, 0, 0, 0, 0],
                ],
                9,
            ),
            ("single cell island no zero", vec![vec![1]], 1),
            ("single zero cell", vec![vec![0]], 1),
            ("leetcode_example2", vec![vec![1, 1], vec![1, 0]], 4),
            // the center touches one island from four sides; counting it four
            // times would give 1 + 4×8 = 33
            (
                "ring counts once",
                vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]],
                9,
            ),
            (
                // flip (2,3) or (3,2): the U (7) + the corner (1) + 1
                "u shape plus a separate island",
                vec![
                    vec![1, 0, 1, 0],
                    vec![1, 0, 1, 0],
                    vec![1, 1, 1, 0],
                    vec![0, 0, 0, 1],
                ],
                9,
            ),
        ];
        for (name, grid, want) in cases {
            assert_eq!(Solution::largest_island(grid), want, "{name}");
        }
    }

    #[test]
    fn largest_island_largest_grids() {
        // LeetCode's largest grid, 500 × 500
        let mut one_zero = vec![vec![1; 500]; 500];
        one_zero[250][250] = 0;
        assert_eq!(Solution::largest_island(one_zero), 250_000);
        assert_eq!(Solution::largest_island(vec![vec![1; 500]; 500]), 250_000);
        assert_eq!(Solution::largest_island(vec![vec![0; 500]; 500]), 1);
        // single cells on a checkerboard: a flip joins four of them
        let checkerboard: Vec<Vec<i32>> = (0..500_usize)
            .map(|row| (0..500_usize).map(|col| ((row + col) % 2) as i32).collect())
            .collect();
        assert_eq!(Solution::largest_island(checkerboard), 5);
    }

    /// The largest 4-connected island of 1s.
    fn largest_component(grid: &[Vec<i32>]) -> usize {
        let n = grid.len();
        let mut seen = vec![vec![false; n]; n];
        let mut best = 0;
        for row in 0..n {
            for col in 0..n {
                if grid[row][col] != 1 || seen[row][col] {
                    continue;
                }
                seen[row][col] = true;
                let (mut stack, mut size) = (vec![(row, col)], 0);
                while let Some((r, c)) = stack.pop() {
                    size += 1;
                    let around = [
                        (r + 1, c),
                        (r, c + 1),
                        (r.wrapping_sub(1), c),
                        (r, c.wrapping_sub(1)),
                    ];
                    for (nr, nc) in around {
                        if nr < n && nc < n && grid[nr][nc] == 1 && !seen[nr][nc] {
                            seen[nr][nc] = true;
                            stack.push((nr, nc));
                        }
                    }
                }
                best = best.max(size);
            }
        }
        best
    }

    #[test]
    fn largest_island_matches_brute_force() {
        // flip each water cell in turn, or none, and measure the largest island
        let mut seed: u64 = 827;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        for trial in 0..500 {
            let n = 1 + next(7) as usize;
            let mut grid: Vec<Vec<i32>> = (0..n)
                .map(|_| (0..n).map(|_| (next(5) < 3) as i32).collect())
                .collect();
            let mut want = largest_component(&grid);
            for row in 0..n {
                for col in 0..n {
                    if grid[row][col] == 0 {
                        grid[row][col] = 1;
                        want = want.max(largest_component(&grid));
                        grid[row][col] = 0;
                    }
                }
            }
            assert_eq!(
                Solution::largest_island(grid.clone()),
                want as i32,
                "trial {trial} {grid:?}"
            );
        }
    }
}
