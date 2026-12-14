//! LeetCode 778 swim in rising water

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 778. Swim in Rising Water
     *
     * grid is an n x n permutation of 0..n²-1. At time t you can swim between
     * adjacent cells whose elevations are both at most t. Find the least t at
     * which (n-1, n-1) can be reached from (0, 0).
     *
     * 1. Binary search on t, checking each t with BFS (here) or DFS
     *    (swim_in_water_dfs): O(n² log n) time, O(n²) space
     * 2. Dijkstra on the highest elevation along the path
     *    (swim_in_water_dijkstra): O(n² log n) time, O(n²) space
     *
     * A step off the top or left edge wraps to a huge index, so one
     * `< n` check covers all four edges.
     * translated from go/dsa/shortest_path/swim_in_rising_water.go
     */
    pub fn swim_in_water(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();

        // check if path exists using only cells with elevation <= t;
        // t never drops below grid[0][0], where the search starts
        let can_reach = |t: i32| {
            let mut visited = vec![vec![false; n]; n];
            visited[0][0] = true;
            let mut queue = VecDeque::from([(0, 0)]);
            while let Some((row, col)) = queue.pop_front() {
                if row == n - 1 && col == n - 1 {
                    return true;
                }
                for (dr, dc) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    let (nr, nc) = (
                        usize::wrapping_add_signed(row, dr),
                        usize::wrapping_add_signed(col, dc),
                    );
                    if nr < n && nc < n && !visited[nr][nc] && grid[nr][nc] <= t {
                        visited[nr][nc] = true;
                        queue.push_back((nr, nc));
                    }
                }
            }
            false
        };

        // binary search on answer t in [grid[0][0], n*n-1]
        let (mut lo, mut hi) = (grid[0][0], (n * n - 1) as i32);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if can_reach(mid) {
                hi = mid; // try smaller t
            } else {
                lo = mid + 1; // need larger t
            }
        }
        lo
    }

    // The recursion goes as deep as the DFS path, at most n² = 2,500 small
    // frames, well inside a test thread's 2 MiB stack.
    pub fn swim_in_water_dfs(grid: Vec<Vec<i32>>) -> i32 {
        fn dfs(
            grid: &[Vec<i32>],
            visited: &mut [Vec<bool>],
            row: usize,
            col: usize,
            t: i32,
        ) -> bool {
            let n = grid.len();
            if grid[row][col] > t {
                return false;
            }
            if row == n - 1 && col == n - 1 {
                return true;
            }
            for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r >= n || c >= n || visited[r][c] {
                    continue;
                }
                visited[r][c] = true;
                if dfs(grid, visited, r, c, t) {
                    return true;
                }
            }
            false
        }

        let n = grid.len();
        let (mut left, mut right) = (grid[0][0], (n * n - 1) as i32);
        while left < right {
            let mid = left + (right - left) / 2;
            let mut visited = vec![vec![false; n]; n]; // reset each iteration
            visited[0][0] = true; // mark start
            if dfs(&grid, &mut visited, 0, 0, mid) {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left
    }

    // Dijkstra
    pub fn swim_in_water_dijkstra(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        let mut heap = BinaryHeap::from([Reverse((grid[0][0], 0, 0))]); // (highest elevation, row, col)
        let mut visited = vec![vec![false; n]; n];
        visited[0][0] = true;

        while let Some(Reverse((t, row, col))) = heap.pop() {
            if row == n - 1 && col == n - 1 {
                return t;
            }

            for (dr, dc) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let (nr, nc) = (
                    usize::wrapping_add_signed(row, dr),
                    usize::wrapping_add_signed(col, dc),
                );
                if nr >= n || nc >= n || visited[nr][nc] {
                    continue;
                }
                visited[nr][nc] = true;
                heap.push(Reverse((t.max(grid[nr][nc]), nr, nc))); // bottleneck = max elevation
            }
        }
        -1
    }
}

/**
 * Tests: Go's cases from go/dsa/shortest_path/swim_in_rising_water_test.go,
 * a check against flooding at every t, LeetCode's largest grid, and a snake
 * that sends the DFS 1,275 calls deep.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Swim = fn(Vec<Vec<i32>>) -> i32;
    const METHODS: [(&str, Swim); 3] = [
        ("swim_in_water", Solution::swim_in_water),
        ("swim_in_water_dfs", Solution::swim_in_water_dfs),
        ("swim_in_water_dijkstra", Solution::swim_in_water_dijkstra),
    ];

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// 0..n²-1 shuffled into an n x n grid, as LeetCode promises
        fn grid(&mut self, n: usize) -> Vec<Vec<i32>> {
            let mut cells: Vec<i32> = (0..(n * n) as i32).collect();
            for i in (1..cells.len()).rev() {
                cells.swap(i, self.below(i as u64 + 1) as usize);
            }
            cells.chunks(n).map(<[i32]>::to_vec).collect()
        }
    }

    /// Floods from (0, 0) at t = grid[0][0], grid[0][0] + 1, ... until the
    /// flood reaches (n-1, n-1).
    fn swim_in_water_brute(grid: &[Vec<i32>]) -> i32 {
        let n = grid.len();
        (grid[0][0]..)
            .find(|&t| {
                let mut seen = vec![vec![false; n]; n];
                seen[0][0] = true;
                let mut stack = vec![(0_usize, 0_usize)];
                while let Some((r, c)) = stack.pop() {
                    for (nr, nc) in [
                        (r + 1, c),
                        (r.wrapping_sub(1), c),
                        (r, c + 1),
                        (r, c.wrapping_sub(1)),
                    ] {
                        if nr < n && nc < n && !seen[nr][nc] && grid[nr][nc] <= t {
                            seen[nr][nc] = true;
                            stack.push((nr, nc));
                        }
                    }
                }
                seen[n - 1][n - 1]
            })
            .expect("t = n²-1 floods every cell")
    }

    #[test]
    fn swim_in_water() {
        let cases: [(Vec<Vec<i32>>, i32); 8] = [
            (vec![vec![0, 2], vec![1, 3]], 3),
            (
                vec![
                    vec![0, 1, 2, 3, 4],
                    vec![24, 23, 22, 21, 5],
                    vec![12, 13, 14, 15, 16],
                    vec![11, 17, 18, 19, 20],
                    vec![10, 9, 8, 7, 6],
                ],
                16,
            ),
            (vec![vec![0]], 0),
            // (0,0)→(1,0)→(1,1): max(0,1,2) = 2
            (vec![vec![0, 3], vec![1, 2]], 2),
            // around the peak: (0,0)→(1,0)→(2,0)→(2,1)→(2,2): max(0,6,5,4,3) = 6
            (vec![vec![0, 7, 1], vec![6, 8, 2], vec![5, 4, 3]], 6),
            // (0,0)→(0,1)→(0,2)→(1,2)→(2,2): max(0,1,2,4,5) = 5
            (vec![vec![0, 1, 2], vec![3, 8, 4], vec![7, 6, 5]], 5),
            // sorted: the answer is the bottom-right cell
            (vec![vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8]], 8),
            // reverse sorted: the start itself is the highest
            (vec![vec![8, 7, 6], vec![5, 4, 3], vec![2, 1, 0]], 8),
        ];
        for (name, f) in METHODS {
            for (grid, want) in &cases {
                assert_eq!(f(grid.clone()), *want, "{name} {grid:?}");
            }
        }
    }

    #[test]
    fn swim_in_water_matches_brute() {
        let mut rng = Rng(778);
        for _ in 0..300 {
            let n = rng.below(6) as usize + 1;
            let grid = rng.grid(n);
            let want = swim_in_water_brute(&grid);
            for (name, f) in METHODS {
                assert_eq!(f(grid.clone()), want, "{name} {grid:?}");
            }
        }
    }

    #[test]
    fn swim_in_water_largest_grids() {
        // LeetCode's limit is n = 50.
        let mut rng = Rng(50);
        for _ in 0..3 {
            let grid = rng.grid(50);
            let want = swim_in_water_brute(&grid);
            for (name, f) in METHODS {
                assert_eq!(f(grid.clone()), want, "{name}");
            }
        }
    }

    #[test]
    fn deep_snake() {
        // A corridor snakes along every even row, turning through one cell
        // of each odd row, and ends below (48, 49) at (49, 49): 1,275 cells
        // holding 0..=1274 in order, so the DFS at t = 1274 recurses through
        // all of them. Every other cell is higher.
        let n = 50;
        let mut path = vec![];
        for r in (0..n).step_by(2) {
            let cols: Vec<usize> = if r % 4 == 0 {
                (0..n).collect()
            } else {
                (0..n).rev().collect()
            };
            path.extend(cols.into_iter().map(|c| (r, c)));
            path.push((r + 1, if r % 4 == 0 { n - 1 } else { 0 }));
        }
        assert_eq!(path.len(), 1275);
        assert_eq!(path[path.len() - 1], (49, 49));
        let mut grid = vec![vec![-1; n]; n];
        for (value, &(r, c)) in path.iter().enumerate() {
            grid[r][c] = value as i32;
        }
        let higher = grid.iter_mut().flatten().filter(|cell| **cell == -1);
        for (value, cell) in (path.len() as i32..).zip(higher) {
            *cell = value;
        }
        for (name, f) in METHODS {
            assert_eq!(f(grid.clone()), 1274, "{name}");
        }
    }
}
