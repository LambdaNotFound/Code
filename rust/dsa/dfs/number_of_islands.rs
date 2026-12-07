//! LeetCode DFS problems: number of islands and island perimeter

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 200. Number of Islands
     *
     * - Given an m x n 2D binary grid grid which represents a map of '1's (land) and '0's (water),
     * - return the number of islands.
     *
     * Each version visits every land cell once and counts one island per
     * connected group. A grid can be one island of 300 × 300 = 90,000 cells,
     * too deep for recursion on a test thread's 2 MiB stack, so the DFS keeps
     * its own stack.
     * DFS: Time: O(m × n), Space: O(m × n)
     * BFS: Time: O(m × n), Space: O(m × n)
     * UF:  Time: O(m × n × log(m × n)), Space: O(m × n)
     * translated from go/dsa/dfs/number_of_islands.go
     */
    pub fn num_islands_dfs(mut grid: Vec<Vec<char>>) -> i32 {
        const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let (m, n) = (grid.len(), grid[0].len());
        let mut islands = 0;
        for i in 0..m {
            for j in 0..n {
                if grid[i][j] != '1' {
                    continue;
                }
                islands += 1;
                grid[i][j] = 'X'; // sink the island as it is found
                let mut stack = vec![(i, j)];
                while let Some((row, col)) = stack.pop() {
                    for (dr, dc) in DIRS {
                        // a step off the top or left edge wraps to usize::MAX, so r < m catches it too
                        let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                        if r < m && c < n && grid[r][c] == '1' {
                            grid[r][c] = 'X';
                            stack.push((r, c));
                        }
                    }
                }
            }
        }
        islands
    }

    // num_islands_bfs: the same, with a queue in place of the stack.
    // Time: O(m × n)
    // Space: O(min(m, n)) on an all-land grid; O(m × n) in the worst case,
    // because an island that branches like a tree puts many cells at the same
    // distance from the start
    pub fn num_islands_bfs(mut grid: Vec<Vec<char>>) -> i32 {
        const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let (m, n) = (grid.len(), grid[0].len());
        let mut islands = 0;
        for i in 0..m {
            for j in 0..n {
                if grid[i][j] != '1' {
                    continue;
                }
                islands += 1;
                grid[i][j] = 'X';
                let mut queue = VecDeque::from([(i, j)]);
                while let Some((row, col)) = queue.pop_front() {
                    for (dr, dc) in DIRS {
                        let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                        if r < m && c < n && grid[r][c] == '1' {
                            grid[r][c] = 'X';
                            queue.push_back((r, c));
                        }
                    }
                }
            }
        }
        islands
    }

    // num_islands_uf: union-find over the cells. Every land cell starts as its
    // own island, and each union that joins two different sets removes one.
    // Go's find recurses; this one halves the path in a loop, which needs no
    // recursion and keeps the same bound.
    // Time: O(m × n × log(m × n)) without union by rank
    // Space: O(m × n)
    pub fn num_islands_uf(grid: Vec<Vec<char>>) -> i32 {
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]]; // path halving
                x = parent[x];
            }
            x
        }

        let (m, n) = (grid.len(), grid[0].len());
        let mut parent: Vec<usize> = (0..m * n).collect(); // cell (i, j) is i * n + j
        let mut count = 0;
        for i in 0..m {
            for j in 0..n {
                if grid[i][j] != '1' {
                    continue;
                }
                count += 1;
                for (r, c) in [(i + 1, j), (i, j + 1)] {
                    // down and right only, so each edge is joined once
                    if r < m && c < n && grid[r][c] == '1' {
                        let (root_a, root_b) =
                            (find(&mut parent, i * n + j), find(&mut parent, r * n + c));
                        if root_a != root_b {
                            parent[root_b] = root_a; // no rank: attach b's root under a's
                            count -= 1;
                        }
                    }
                }
            }
        }
        count
    }

    /**
     * 463. Island Perimeter
     *
     * The grid holds exactly one island, with no lakes. DFS from its first cell:
     * every step off the grid or into water crosses one edge of the perimeter.
     * A visited cell is marked 2, as in Go; the grid is owned, so marking it
     * costs the caller nothing.
     *
     * Time: O(m × n)
     * Space: O(m × n) for the stack
     * translated from go/dsa/dfs/number_of_islands.go
     */
    pub fn island_perimeter(mut grid: Vec<Vec<i32>>) -> i32 {
        const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        const WATER: i32 = 0;
        const LAND: i32 = 1;
        const VISITED: i32 = 2;

        let (rows, cols) = (grid.len(), grid[0].len());
        let Some(start) = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .find(|&(r, c)| grid[r][c] == LAND)
        else {
            return 0;
        };

        grid[start.0][start.1] = VISITED;
        let mut stack = vec![start];
        let mut perimeter = 0;
        while let Some((row, col)) = stack.pop() {
            for (dr, dc) in DIRS {
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r >= rows || c >= cols || grid[r][c] == WATER {
                    perimeter += 1; // this side faces the edge of the grid or water
                } else if grid[r][c] == LAND {
                    grid[r][c] = VISITED;
                    stack.push((r, c));
                }
            }
        }
        perimeter
    }

    // island_perimeter_claude: count instead of walking — each land cell adds
    // one for every side that faces water or the edge of the grid.
    // Time: O(m × n)
    // Space: O(1)
    pub fn island_perimeter_claude(grid: Vec<Vec<i32>>) -> i32 {
        const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let (rows, cols) = (grid.len(), grid[0].len());
        (0..rows)
            .flat_map(|row| (0..cols).map(move |col| (row, col)))
            .filter(|&(row, col)| grid[row][col] == 1)
            .flat_map(|(row, col)| {
                DIRS.map(|(dr, dc)| (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc)))
            })
            .filter(|&(r, c)| r >= rows || c >= cols || grid[r][c] == 0)
            .count() as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/dfs/number_of_islands_test.go and
 * island_perimeter_test.go, run on every version, plus grids at LeetCode's
 * largest sizes and a check that the three 200 versions agree on random grids.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Islands = fn(Vec<Vec<char>>) -> i32;
    type Perimeter = fn(Vec<Vec<i32>>) -> i32;

    const ISLANDS: [(&str, Islands); 3] = [
        ("dfs", Solution::num_islands_dfs),
        ("bfs", Solution::num_islands_bfs),
        ("uf", Solution::num_islands_uf),
    ];
    const PERIMETERS: [(&str, Perimeter); 2] = [
        ("dfs", Solution::island_perimeter),
        ("claude", Solution::island_perimeter_claude),
    ];

    fn grid_of(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }

    #[test]
    fn num_islands() {
        // same cases as Test_numIslandsAllImpl in go/dsa/dfs/number_of_islands_test.go
        let cases: [(&str, &[&str], i32); 11] = [
            (
                "leetcode_example1",
                &["11110", "11010", "11000", "00000"],
                1,
            ),
            (
                "leetcode_example2",
                &["11000", "11000", "00100", "00011"],
                3,
            ),
            ("all_water", &["00", "00"], 0),
            ("all_land", &["11", "11"], 1),
            ("diagonal_not_connected", &["10", "01"], 2),
            ("single_land", &["1"], 1),
            ("single_water", &["0"], 0),
            ("checkerboard", &["101", "010", "101"], 5),
            (
                "snake_is_one_island",
                &["11111", "00001", "11111", "10000", "11111"],
                1,
            ),
            ("ring_around_a_lake", &["111", "101", "111"], 1),
            ("land_only_on_the_far_edges", &["1001", "0000", "1001"], 4),
        ];
        for (name, rows, want) in cases {
            for (method, num_islands) in ISLANDS {
                assert_eq!(num_islands(grid_of(rows)), want, "{method}: {name}");
            }
        }
    }

    #[test]
    fn num_islands_largest_grids() {
        // LeetCode's largest grid, 300 × 300: one island of 90,000 cells,
        // 150 stripes, and a checkerboard of 45,000 single cells
        let all_land = vec![vec!['1'; 300]; 300];
        let stripes: Vec<Vec<char>> = (0..300_usize)
            .map(|row| vec![if row.is_multiple_of(2) { '1' } else { '0' }; 300])
            .collect();
        let checkerboard: Vec<Vec<char>> = (0..300_usize)
            .map(|row| {
                (0..300)
                    .map(|col| {
                        if (row + col).is_multiple_of(2) {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect()
            })
            .collect();
        for (method, num_islands) in ISLANDS {
            assert_eq!(num_islands(all_land.clone()), 1, "{method}: all land");
            assert_eq!(num_islands(stripes.clone()), 150, "{method}: stripes");
            assert_eq!(
                num_islands(checkerboard.clone()),
                45_000,
                "{method}: checkerboard"
            );
        }
    }

    #[test]
    fn num_islands_versions_agree() {
        let mut seed: u64 = 200;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        for trial in 0..300 {
            let (m, n) = (1 + next(12) as usize, 1 + next(12) as usize);
            let grid: Vec<Vec<char>> = (0..m)
                .map(|_| {
                    (0..n)
                        .map(|_| if next(2) == 0 { '1' } else { '0' })
                        .collect()
                })
                .collect();
            let want = Solution::num_islands_dfs(grid.clone());
            for (method, num_islands) in ISLANDS {
                assert_eq!(
                    num_islands(grid.clone()),
                    want,
                    "{method}: trial {trial} {grid:?}"
                );
            }
        }
    }

    #[test]
    fn island_perimeter() {
        // same cases as Test_islandPerimeter in go/dsa/dfs/island_perimeter_test.go
        let cases: [(&str, Vec<Vec<i32>>, i32); 8] = [
            (
                "leetcode_example",
                vec![
                    vec![0, 1, 0, 0],
                    vec![1, 1, 1, 0],
                    vec![0, 1, 0, 0],
                    vec![1, 1, 0, 0],
                ],
                16,
            ),
            ("single_land_cell", vec![vec![1]], 4),
            ("all_water", vec![vec![0, 0], vec![0, 0]], 0),
            ("row_of_three", vec![vec![1, 1, 1]], 8),
            ("2x2_solid", vec![vec![1, 1], vec![1, 1]], 8),
            ("leetcode_example3", vec![vec![1, 0]], 4),
            (
                "away_from_the_border",
                vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]],
                4,
            ),
            ("l_shape", vec![vec![1, 0], vec![1, 1]], 8),
        ];
        for (name, grid, want) in cases {
            for (method, island_perimeter) in PERIMETERS {
                assert_eq!(island_perimeter(grid.clone()), want, "{method}: {name}");
            }
        }
    }

    #[test]
    fn island_perimeter_largest_grids() {
        // LeetCode's largest grid, 100 × 100: all land, then one full row
        let full = vec![vec![1; 100]; 100];
        let mut one_row = vec![vec![0; 100]; 100];
        one_row[50].fill(1);
        for (method, island_perimeter) in PERIMETERS {
            assert_eq!(island_perimeter(full.clone()), 400, "{method}: full");
            assert_eq!(island_perimeter(one_row.clone()), 202, "{method}: one row");
        }
    }
}
