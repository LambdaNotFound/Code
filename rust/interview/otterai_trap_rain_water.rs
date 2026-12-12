//! OtterAI mock interview: trapping rain water on a 2D height map

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /**
     * 407. Trapping Rain Water II
     *
     * Water leaves the map only over its edge, so flood inward from the
     * border. A min-heap holds the frontier, each cell with the water level
     * it can hold, the lowest wall between it and the edge. The lowest
     * frontier cell bounds every unvisited neighbour: the neighbour fills up
     * to that level, or stays at its own height when it is taller, and joins
     * the frontier at the higher of the two.
     *
     * Time: O(mn log(mn))
     * Space: O(mn)
     * translated from go/interview/otterai_trap_rain_water.go
     */
    pub fn trap_rain_water(height_map: Vec<Vec<i32>>) -> i32 {
        let (m, n) = (height_map.len(), height_map[0].len());
        let mut visited = vec![vec![false; n]; m];
        // Reverse((level, row, col)): the lowest level on top
        let mut frontier = BinaryHeap::new();
        for (i, row) in height_map.iter().enumerate() {
            for (j, &height) in row.iter().enumerate() {
                if i == 0 || i == m - 1 || j == 0 || j == n - 1 {
                    visited[i][j] = true;
                    frontier.push(Reverse((height, i, j)));
                }
            }
        }

        let mut water = 0;
        while let Some(Reverse((level, row, col))) = frontier.pop() {
            let neighbours = [
                (row, col + 1),
                (row, col.wrapping_sub(1)),
                (row.wrapping_sub(1), col),
                (row + 1, col),
            ];
            for (r, c) in neighbours {
                // wrapping_sub turns -1 into usize::MAX, which fails the bounds check
                if r >= m || c >= n || visited[r][c] {
                    continue;
                }
                visited[r][c] = true;
                let height = height_map[r][c];
                water += (level - height).max(0);
                frontier.push(Reverse((level.max(height), r, c)));
            }
        }
        water
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Relaxes each cell's water level to a fixpoint: a border cell holds
    /// nothing above its height, an inner cell's level is the higher of its
    /// own height and its lowest neighbour's level. O((mn)^2).
    fn trap_naive(height_map: &[Vec<i32>]) -> i32 {
        let (m, n) = (height_map.len(), height_map[0].len());
        let mut level: Vec<Vec<i32>> = (0..m)
            .map(|i| {
                (0..n)
                    .map(|j| {
                        if i == 0 || i == m - 1 || j == 0 || j == n - 1 {
                            height_map[i][j]
                        } else {
                            i32::MAX
                        }
                    })
                    .collect()
            })
            .collect();
        let mut changed = true;
        while changed {
            changed = false;
            for i in 1..m.saturating_sub(1) {
                for j in 1..n.saturating_sub(1) {
                    let low = level[i - 1][j]
                        .min(level[i + 1][j])
                        .min(level[i][j - 1])
                        .min(level[i][j + 1]);
                    let next = height_map[i][j].max(low);
                    if next < level[i][j] {
                        level[i][j] = next;
                        changed = true;
                    }
                }
            }
        }
        (0..m)
            .flat_map(|i| (0..n).map(move |j| (i, j)))
            .map(|(i, j)| level[i][j] - height_map[i][j])
            .sum()
    }

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        fn height_map(&mut self, m: usize, n: usize, max_height: i32) -> Vec<Vec<i32>> {
            (0..m)
                .map(|_| {
                    (0..n)
                        .map(|_| self.below(max_height as u64 + 1) as i32)
                        .collect()
                })
                .collect()
        }
    }

    #[test]
    fn examples_and_edges() {
        let cases: Vec<(&str, Vec<Vec<i32>>, i32)> = vec![
            (
                "leetcode_example_1",
                vec![
                    vec![1, 4, 3, 1, 3, 2],
                    vec![3, 2, 1, 3, 2, 4],
                    vec![2, 3, 3, 2, 3, 1],
                ],
                4,
            ),
            (
                "leetcode_example_2",
                vec![
                    vec![3, 3, 3, 3, 3],
                    vec![3, 2, 2, 2, 3],
                    vec![3, 2, 1, 2, 3],
                    vec![3, 2, 2, 2, 3],
                    vec![3, 3, 3, 3, 3],
                ],
                10,
            ),
            ("flat_surface_no_water", vec![vec![1; 3]; 3], 0),
            ("single_row_no_water", vec![vec![1, 2, 3, 4, 5]], 0),
            (
                "single_column_no_water",
                vec![vec![1], vec![2], vec![3], vec![4], vec![5]],
                0,
            ),
            ("too_small_no_interior", vec![vec![5, 5], vec![5, 5]], 0),
            ("single_cell", vec![vec![7]], 0),
            (
                "one_pit",
                vec![vec![5, 5, 5], vec![5, 0, 5], vec![5, 5, 5]],
                5,
            ),
            (
                "leak_through_low_wall",
                vec![vec![5, 5, 5], vec![5, 0, 5], vec![5, 2, 5]],
                2,
            ),
            (
                "tall_inner_cell_holds_none",
                vec![vec![3, 3, 3, 3], vec![3, 1, 9, 3], vec![3, 3, 3, 3]],
                2,
            ),
        ];
        for (name, height_map, want) in cases {
            assert_eq!(Solution::trap_rain_water(height_map), want, "{name}");
        }
    }

    #[test]
    fn matches_naive() {
        let mut rng = Rng(407);
        for _ in 0..500 {
            let (m, n) = (1 + rng.below(8) as usize, 1 + rng.below(8) as usize);
            let max_height = rng.below(10) as i32;
            let height_map = rng.height_map(m, n, max_height);
            assert_eq!(
                Solution::trap_rain_water(height_map.clone()),
                trap_naive(&height_map),
                "{height_map:?}"
            );
        }
    }

    #[test]
    fn bowl_200x200() {
        // LeetCode's limits: m, n <= 200, heights <= 2*10^4.
        let (size, wall) = (200, 20_000);
        let height_map: Vec<Vec<i32>> = (0..size)
            .map(|i| {
                (0..size)
                    .map(|j| {
                        if i == 0 || i == size - 1 || j == 0 || j == size - 1 {
                            wall
                        } else {
                            0
                        }
                    })
                    .collect()
            })
            .collect();
        let inner = (size - 2) * (size - 2);
        assert_eq!(Solution::trap_rain_water(height_map), inner * wall);
    }

    #[test]
    fn random_60x60_matches_naive() {
        let height_map = Rng(1).height_map(60, 60, 20_000);
        assert_eq!(
            Solution::trap_rain_water(height_map.clone()),
            trap_naive(&height_map)
        );
    }
}
