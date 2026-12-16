//! Depth-first search on grids and graphs: counting connected regions,
//! measuring each region, and counting components of an edge list.
//!
//! The main thread's stack is 8 MiB and a test thread's only 2 MiB, so a
//! recursive flood fill over a 300x300 island (90000 frames) can overflow.
//! These templates keep an explicit stack instead.
//! Lines marked SLOT change from problem to problem.

const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn neighbors(r: usize, c: usize, rows: usize, cols: usize) -> impl Iterator<Item = (usize, usize)> {
    DIRS.iter().filter_map(move |&(dr, dc)| {
        let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
        (nr < rows && nc < cols).then_some((nr, nc))
    })
}

/// Flood-fills the region containing `(r, c)` with `to`, returning its size.
/// Cells are marked when pushed, so none is pushed twice.
fn fill<T: Copy + PartialEq>(grid: &mut [Vec<T>], r: usize, c: usize, from: T, to: T) -> usize {
    let (rows, cols) = (grid.len(), grid[0].len());
    grid[r][c] = to;
    let mut stack = vec![(r, c)];
    let mut size = 0;
    while let Some((r, c)) = stack.pop() {
        size += 1; // SLOT: what one cell contributes
        for (nr, nc) in neighbors(r, c, rows, cols) {
            if grid[nr][nc] == from {
                // SLOT: in the region?
                grid[nr][nc] = to;
                stack.push((nr, nc));
            }
        }
    }
    size
}

/// Counts groups of edge-connected `'1'` cells, sinking each in place. 200, 733.
pub fn num_islands(grid: &mut [Vec<char>]) -> usize {
    let mut count = 0;
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if grid[r][c] == '1' {
                fill(grid, r, c, '1', '0');
                count += 1;
            }
        }
    }
    count
}

/// Largest island's cell count; each fill measures its region. 695, 463, 827.
pub fn max_area_of_island(grid: &mut [Vec<i32>]) -> usize {
    let mut best = 0;
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if grid[r][c] == 1 {
                best = best.max(fill(grid, r, c, 1, 0));
            }
        }
    }
    best
}

/// Connected components of an undirected graph. 323, 547, 1971.
pub fn count_components(n: usize, edges: &[[usize; 2]]) -> usize {
    let mut adj = vec![Vec::new(); n];
    for &[u, v] in edges {
        adj[u].push(v);
        adj[v].push(u); // SLOT: drop for a directed graph
    }
    let mut seen = vec![false; n];
    let mut count = 0;
    for start in 0..n {
        if seen[start] {
            continue;
        }
        count += 1;
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(u) = stack.pop() {
            for &v in &adj[u] {
                if !seen[v] {
                    seen[v] = true;
                    stack.push(v);
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn islands() {
        let mut grid: Vec<Vec<char>> = ["11000", "11000", "00100", "00011"]
            .iter()
            .map(|s| s.chars().collect())
            .collect();
        assert_eq!(num_islands(&mut grid), 3);
        let mut grid = vec![vec![0, 1, 1, 0], vec![0, 1, 0, 0], vec![1, 0, 1, 1]];
        assert_eq!(max_area_of_island(&mut grid), 3);
    }

    #[test]
    fn deep_region_does_not_overflow() {
        let mut grid = vec![vec![1; 300]; 300];
        assert_eq!(max_area_of_island(&mut grid), 90_000);
    }

    #[test]
    fn components() {
        assert_eq!(count_components(5, &[[0, 1], [1, 2], [3, 4]]), 2);
        assert_eq!(count_components(4, &[]), 4);
    }
}
