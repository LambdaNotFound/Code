//! Backtracking (choose / explore / un-choose): subsets, permutations,
//! combination sums, grid word search, and constraint placement (N-Queens).
//! Closures can't recurse in Rust, so each template uses an inner `fn` that
//! takes the shared state as `&mut` parameters.
//! Lines marked SLOT change from problem to problem.

/// Every distinct subset. 78, 90; 77 records only paths of length k.
pub fn subsets_with_dup(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
    fn dfs(nums: &[i32], start: usize, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
        res.push(path.clone()); // SLOT: when to record
        for i in start..nums.len() {
            if i > start && nums[i] == nums[i - 1] {
                continue; // same value at the same depth: a duplicate branch
            }
            path.push(nums[i]); // choose
            dfs(nums, i + 1, path, res); // explore
            path.pop(); // un-choose
        }
    }
    nums.sort_unstable();
    let mut res = Vec::new();
    dfs(&nums, 0, &mut Vec::new(), &mut res);
    res
}

/// Every distinct ordering. A duplicate goes on only after its left twin,
/// fixing their relative order. 46, 47.
pub fn permute_unique(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
    fn dfs(nums: &[i32], used: &mut [bool], path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
        if path.len() == nums.len() {
            // SLOT: is the path complete?
            res.push(path.clone());
            return;
        }
        for i in 0..nums.len() {
            if used[i] || (i > 0 && nums[i] == nums[i - 1] && !used[i - 1]) {
                continue;
            }
            used[i] = true;
            path.push(nums[i]);
            dfs(nums, used, path, res);
            path.pop();
            used[i] = false;
        }
    }
    nums.sort_unstable();
    let mut res = Vec::new();
    let mut used = vec![false; nums.len()];
    dfs(
        &nums,
        &mut used,
        &mut Vec::with_capacity(nums.len()),
        &mut res,
    );
    res
}

/// Combinations summing to `target`, each candidate reusable. 39, 40.
pub fn combination_sum(mut candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
    fn dfs(c: &[i32], start: usize, remain: i32, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
        if remain == 0 {
            res.push(path.clone());
            return;
        }
        // SLOT: prune; sorted, so the first candidate that is too big ends the loop
        for i in (start..c.len()).take_while(|&i| c[i] <= remain) {
            path.push(c[i]);
            dfs(c, i, remain - c[i], path, res); // SLOT: i reuses, i + 1 doesn't
            path.pop();
        }
    }
    candidates.sort_unstable();
    let mut res = Vec::new();
    dfs(&candidates, 0, target, &mut Vec::new(), &mut res);
    res
}

/// Whether `word` traces edge-adjacent cells without reuse. 79, 212.
pub fn exist(board: &mut [Vec<char>], word: &str) -> bool {
    fn dfs(board: &mut [Vec<char>], word: &[char], r: usize, c: usize) -> bool {
        if board[r][c] != word[0] {
            return false;
        }
        if word.len() == 1 {
            return true;
        }
        let (rows, cols) = (board.len(), board[0].len());
        let saved = std::mem::replace(&mut board[r][c], '#'); // choose: mark visited
        let found = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dr, dc)| {
            match (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
                (Some(nr), Some(nc)) if nr < rows && nc < cols => dfs(board, &word[1..], nr, nc),
                _ => false,
            }
        });
        board[r][c] = saved; // un-choose
        found
    }
    let word: Vec<char> = word.chars().collect();
    if word.is_empty() {
        return true;
    }
    let cols = board.first().map_or(0, Vec::len);
    (0..board.len()).any(|r| (0..cols).any(|c| dfs(board, &word, r, c)))
}

/// Counts placements of `n` non-attacking queens. 51, 52; 37 (Sudoku).
pub fn total_n_queens(n: usize) -> usize {
    struct Board {
        n: usize,
        cols: Vec<bool>,
        diag: Vec<bool>, // r + c
        anti: Vec<bool>, // r + n - c (shifted so it stays a usize)
    }
    fn place(b: &mut Board, r: usize) -> usize {
        if r == b.n {
            return 1; // SLOT: 51 records the board here
        }
        let mut count = 0;
        for c in 0..b.n {
            let (d, a) = (r + c, r + b.n - c);
            if b.cols[c] || b.diag[d] || b.anti[a] {
                continue;
            }
            (b.cols[c], b.diag[d], b.anti[a]) = (true, true, true);
            count += place(b, r + 1);
            (b.cols[c], b.diag[d], b.anti[a]) = (false, false, false);
        }
        count
    }
    let mut b = Board {
        n,
        cols: vec![false; n],
        diag: vec![false; 2 * n],
        anti: vec![false; 2 * n + 1],
    };
    place(&mut b, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subsets_skip_duplicates() {
        let want: Vec<Vec<i32>> = vec![
            vec![],
            vec![1],
            vec![1, 2],
            vec![1, 2, 2],
            vec![2],
            vec![2, 2],
        ];
        assert_eq!(subsets_with_dup(vec![2, 1, 2]), want);
    }

    #[test]
    fn permutations_skip_duplicates() {
        assert_eq!(
            permute_unique(vec![1, 2, 1]),
            vec![vec![1, 1, 2], vec![1, 2, 1], vec![2, 1, 1]]
        );
    }

    #[test]
    fn combination_sum_reuses() {
        assert_eq!(
            combination_sum(vec![2, 3, 6, 7], 7),
            vec![vec![2, 2, 3], vec![7]]
        );
    }

    #[test]
    fn exist_marks_and_restores() {
        let board = || {
            ["ABCE", "SFCS", "ADEE"]
                .map(|s| s.chars().collect::<Vec<_>>())
                .to_vec()
        };
        assert!(exist(&mut board(), "ABCCED"));
        assert!(exist(&mut board(), "SEE"));
        assert!(!exist(&mut board(), "ABCB"));
    }

    #[test]
    fn n_queens_counts() {
        assert_eq!(total_n_queens(4), 2);
        assert_eq!(total_n_queens(8), 92);
    }
}
