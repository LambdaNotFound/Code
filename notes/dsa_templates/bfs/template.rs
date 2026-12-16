//! Breadth-first search: grid shortest path, multi-source distances, shortest
//! path over an implicit state graph, and bidirectional search.
//! Lines marked SLOT change from problem to problem.

use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)]; // SLOT: 8 for 1091

/// In-bounds neighbors of `(r, c)`. `checked_add_signed` returns `None`
/// below zero, so no `as isize` round trip is needed.
fn neighbors(r: usize, c: usize, rows: usize, cols: usize) -> impl Iterator<Item = (usize, usize)> {
    DIRS.iter().filter_map(move |&(dr, dc)| {
        let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
        (nr < rows && nc < cols).then_some((nr, nc))
    })
}

/// Fewest steps from top-left to bottom-right through 0 cells, or `None`.
/// Level by level; a cell is marked when it is enqueued. 1091, 1293.
pub fn shortest_path_grid(grid: &[Vec<i32>]) -> Option<usize> {
    let (rows, cols) = (grid.len(), grid[0].len());
    if grid[0][0] != 0 {
        return None;
    }
    let mut visited = vec![vec![false; cols]; rows];
    visited[0][0] = true;
    let mut queue = VecDeque::from([(0, 0)]);
    let mut steps = 0;
    while !queue.is_empty() {
        for _ in 0..queue.len() {
            // exactly one level
            let (r, c) = queue.pop_front()?;
            if (r, c) == (rows - 1, cols - 1) {
                return Some(steps); // SLOT: goal test
            }
            for (nr, nc) in neighbors(r, c, rows, cols) {
                if grid[nr][nc] == 0 && !visited[nr][nc] {
                    // SLOT: passable?
                    visited[nr][nc] = true;
                    queue.push_back((nr, nc));
                }
            }
        }
        steps += 1;
    }
    None
}

/// Each cell's distance to the nearest 0 cell. `None` marks "not reached
/// yet" and doubles as the visited set. 542, 994, 286, 1162.
pub fn multi_source_distances(grid: &[Vec<i32>]) -> Vec<Vec<usize>> {
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![None; cols]; rows];
    let mut queue = VecDeque::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == 0 {
                // SLOT: which cells are sources
                dist[r][c] = Some(0);
                queue.push_back((r, c));
            }
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap_or(0);
        for (nr, nc) in neighbors(r, c, rows, cols) {
            if dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    dist.into_iter()
        .map(|row| row.into_iter().map(|d| d.unwrap_or(usize::MAX)).collect())
        .collect()
}

/// Fewest moves from `start` to a goal state in an implicit graph, or `None`.
/// The state type carries whatever the problem needs. 127, 365, 752, 773, 1197.
pub fn shortest_path<S, I>(
    start: S,
    is_goal: impl Fn(&S) -> bool,
    next: impl Fn(&S) -> I,
) -> Option<usize>
where
    S: Eq + Hash + Clone,
    I: IntoIterator<Item = S>,
{
    let mut seen = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start, 0)]); // carrying the distance replaces the level loop
    while let Some((state, steps)) = queue.pop_front() {
        if is_goal(&state) {
            return Some(steps);
        }
        for n in next(&state) {
            if seen.insert(n.clone()) {
                queue.push_back((n, steps + 1));
            }
        }
    }
    None
}

/// Fewest moves between `start` and `goal` in an undirected implicit graph.
/// Grow the smaller frontier one level at a time; stop when a neighbor is in
/// the other frontier. About 2·b^(d/2) states instead of b^d. 127, 433, 752.
pub fn bidirectional_bfs<S, I>(start: S, goal: S, next: impl Fn(&S) -> I) -> Option<usize>
where
    S: Eq + Hash + Clone,
    I: IntoIterator<Item = S>,
{
    if start == goal {
        return Some(0);
    }
    let mut seen = HashSet::from([start.clone(), goal.clone()]);
    let (mut front, mut back) = (HashSet::from([start]), HashSet::from([goal]));
    let mut steps = 0;
    while !front.is_empty() && !back.is_empty() {
        steps += 1;
        if front.len() > back.len() {
            std::mem::swap(&mut front, &mut back); // always grow the smaller side
        }
        let mut grown = HashSet::new();
        for s in &front {
            for n in next(s) {
                if back.contains(&n) {
                    return Some(steps); // the two searches meet
                }
                if seen.insert(n.clone()) {
                    grown.insert(n);
                }
            }
        }
        front = grown;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_shortest_path() {
        assert_eq!(
            shortest_path_grid(&[vec![0, 0, 0], vec![1, 1, 0], vec![1, 1, 0]]),
            Some(4)
        );
        assert_eq!(shortest_path_grid(&[vec![0, 1], vec![1, 0]]), None);
    }

    #[test]
    fn multi_source() {
        let got = multi_source_distances(&[vec![0, 0, 0], vec![0, 1, 0], vec![1, 1, 1]]);
        assert_eq!(got, vec![vec![0, 0, 0], vec![0, 1, 0], vec![1, 2, 1]]);
    }

    #[test]
    fn implicit_graph() {
        assert_eq!(shortest_path(0, |&x| x == 10, |&x| [x + 1, x * 2]), Some(5));
    }

    fn ladder(words: &[&str]) -> impl Fn(&String) -> Vec<String> {
        let words: HashSet<String> = words.iter().map(|w| w.to_string()).collect();
        move |w: &String| {
            let mut out = Vec::new();
            let mut b = w.clone().into_bytes();
            for i in 0..b.len() {
                let orig = b[i];
                for ch in b'a'..=b'z' {
                    b[i] = ch;
                    let cand = String::from_utf8(b.clone()).unwrap();
                    if ch != orig && words.contains(&cand) {
                        out.push(cand);
                    }
                }
                b[i] = orig;
            }
            out
        }
    }

    #[test]
    fn bidirectional_meets_in_the_middle() {
        let next = ladder(&["hot", "dot", "dog", "lot", "log", "cog"]);
        assert_eq!(
            bidirectional_bfs("hit".to_string(), "cog".to_string(), &next),
            Some(4)
        );
        let next = ladder(&["hot", "dot", "lot"]);
        assert_eq!(
            bidirectional_bfs("hit".to_string(), "cog".to_string(), &next),
            None
        );
    }
}
