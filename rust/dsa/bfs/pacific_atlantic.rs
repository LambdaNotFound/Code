use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /**
     * 417. Pacific Atlantic Water Flow
     *
     * multi-source BFS, DFS
     *
     * Search uphill from each ocean's border cells. The answer is every cell
     * that both searches reach.
     *
     * Time: O(m * n) Space: O(m * n)
     * translated from go/dsa/bfs/pacific_atlantic.go
     */
    // Go's DFS is recursive. This one keeps its own stack, because on a
    // 200 x 200 grid the recursion can go 40,000 calls deep.
    pub fn pacific_atlantic_dfs(heights: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        Self::reached_by_both(&heights, |mut stack| {
            let mut reachable = Self::mark(&heights, &stack);
            while let Some((row, col)) = stack.pop() {
                for (r, c) in Self::uphill(&heights, row, col) {
                    if !reachable[r][c] {
                        reachable[r][c] = true;
                        stack.push((r, c));
                    }
                }
            }
            reachable
        })
    }

    // The same search with a queue: cells come out in order of distance.
    pub fn pacific_atlantic_bfs(heights: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        Self::reached_by_both(&heights, |border| {
            let mut reachable = Self::mark(&heights, &border); // on seed, not on dequeue
            let mut queue = VecDeque::from(border);
            while let Some((row, col)) = queue.pop_front() {
                for (r, c) in Self::uphill(&heights, row, col) {
                    if !reachable[r][c] {
                        reachable[r][c] = true;
                        queue.push_back((r, c));
                    }
                }
            }
            reachable
        })
    }

    /// Runs `search` from each ocean's border and returns the cells both reach.
    fn reached_by_both(
        heights: &[Vec<i32>],
        search: impl Fn(Vec<(usize, usize)>) -> Vec<Vec<bool>>,
    ) -> Vec<Vec<i32>> {
        let (m, n) = (heights.len(), heights.first().map_or(0, Vec::len));
        let cells = || (0..m).flat_map(move |r| (0..n).map(move |c| (r, c)));

        let pacific = search(cells().filter(|&(r, c)| r == 0 || c == 0).collect());
        let atlantic = search(cells().filter(|&(r, c)| r == m - 1 || c == n - 1).collect());
        cells()
            .filter(|&(r, c)| pacific[r][c] && atlantic[r][c])
            .map(|(r, c)| vec![r as i32, c as i32])
            .collect()
    }

    /// A grid the size of `heights` that is true only at `cells`.
    fn mark(heights: &[Vec<i32>], cells: &[(usize, usize)]) -> Vec<Vec<bool>> {
        let mut grid: Vec<Vec<bool>> = heights.iter().map(|row| vec![false; row.len()]).collect();
        for &(r, c) in cells {
            grid[r][c] = true;
        }
        grid
    }

    /// The neighbors at least as high, from which water can flow to this cell.
    fn uphill(
        heights: &[Vec<i32>],
        row: usize,
        col: usize,
    ) -> impl Iterator<Item = (usize, usize)> {
        const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
        DIRS.into_iter()
            // a step off the top or left edge wraps to usize::MAX, where
            // get() finds nothing, as it does past the other two edges
            .map(move |(dr, dc)| (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc)))
            .filter(move |&(r, c)| {
                heights
                    .get(r)
                    .and_then(|cells| cells.get(c))
                    .is_some_and(|&height| height >= heights[row][col])
            })
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn pacific_atlantic() {
        type Grid = &'static [&'static [i32]];
        let cases: &[(Grid, &[[i32; 2]])] = &[
            // same cases as Test_pacificAtlantic in go/dsa/bfs/pacific_atlantic_test.go
            (
                &[
                    &[1, 2, 2, 3, 5],
                    &[3, 2, 3, 4, 4],
                    &[2, 4, 5, 3, 1],
                    &[6, 7, 1, 4, 5],
                    &[5, 1, 1, 2, 4],
                ],
                &[[0, 4], [1, 3], [1, 4], [2, 2], [3, 0], [3, 1], [4, 0]],
            ),
            (&[&[1]], &[[0, 0]]),
            (&[&[1, 1], &[1, 1]], &[[0, 0], [0, 1], [1, 0], [1, 1]]),
            (
                &[&[1, 2, 3], &[4, 5, 6], &[7, 8, 9]],
                &[[0, 2], [1, 2], [2, 0], [2, 1], [2, 2]],
            ),
            (&[], &[]),
            (&[&[]], &[]),
        ];
        for &(heights, want) in cases {
            let heights: Vec<Vec<i32>> = heights.iter().map(|row| row.to_vec()).collect();
            assert_eq!(Solution::pacific_atlantic_dfs(heights.clone()), want);
            assert_eq!(Solution::pacific_atlantic_bfs(heights), want);
        }
    }

    #[test]
    fn pacific_atlantic_largest_grid() {
        // flat, so every cell reaches both oceans
        let heights = vec![vec![1; 200]; 200];
        assert_eq!(
            Solution::pacific_atlantic_dfs(heights.clone()).len(),
            40_000
        );
        assert_eq!(Solution::pacific_atlantic_bfs(heights).len(), 40_000);
    }
}
