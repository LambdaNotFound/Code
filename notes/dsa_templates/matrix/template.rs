//! 2-D arrays: spiral traversal by shrinking bounds, rotation as transpose
//! plus reverse, in-place markers in the first row and column, and
//! staircase search in a sorted matrix.
//!
//! Bounds that move inward from both sides are kept half-open
//! (`top..bottom`, `left..right`) so no `usize` ever needs to reach -1.
//! Lines marked SLOT change from problem to problem.

use std::cmp::Ordering;

/// Values in clockwise spiral order; four shrinking bounds. 54, 59, 885.
pub fn spiral_order(m: &[Vec<i32>]) -> Vec<i32> {
    let (mut top, mut bottom, mut left, mut right) = (0, m.len(), 0, m[0].len());
    let mut out = Vec::with_capacity(bottom * right);
    while top < bottom && left < right {
        out.extend((left..right).map(|c| m[top][c]));
        top += 1;
        out.extend((top..bottom).map(|r| m[r][right - 1]));
        right -= 1;
        if top < bottom {
            // a single remaining row is walked once
            out.extend((left..right).rev().map(|c| m[bottom - 1][c]));
            bottom -= 1;
        }
        if left < right {
            // a single remaining column is walked once
            out.extend((top..bottom).rev().map(|r| m[r][left]));
            left += 1;
        }
    }
    out
}

/// Rotates a square matrix 90° clockwise in place: transpose, reverse rows. 48.
pub fn rotate(m: &mut [Vec<i32>]) {
    let n = m.len();
    for i in 0..n {
        // Row i and the rows below it are disjoint borrows, so cells can swap.
        let (upper, lower) = m.split_at_mut(i + 1);
        let row_i = &mut upper[i];
        for (k, row_j) in lower.iter_mut().enumerate() {
            std::mem::swap(&mut row_i[i + 1 + k], &mut row_j[i]);
        }
    }
    for row in m.iter_mut() {
        row.reverse(); // SLOT: which axis to flip
    }
}

/// Zeroes the row and column of every 0, O(1) extra space. 73, 289.
pub fn set_zeroes(m: &mut [Vec<i32>]) {
    let (rows, cols) = (m.len(), m[0].len());
    let row0 = m[0].contains(&0);
    let col0 = m.iter().any(|row| row[0] == 0);
    for r in 1..rows {
        for c in 1..cols {
            if m[r][c] == 0 {
                m[r][0] = 0; // markers
                m[0][c] = 0;
            }
        }
    }
    for r in 1..rows {
        for c in 1..cols {
            if m[r][0] == 0 || m[0][c] == 0 {
                m[r][c] = 0;
            }
        }
    }
    if row0 {
        m[0].fill(0);
    }
    if col0 {
        m.iter_mut().for_each(|row| row[0] = 0);
    }
}

/// Staircase search from the top-right corner, O(rows + cols). 240, 1351, 74.
pub fn search_sorted(m: &[Vec<i32>], target: i32) -> bool {
    let (mut r, mut c) = (0, m[0].len()); // c is one past the current column
    while r < m.len() && c > 0 {
        match m[r][c - 1].cmp(&target) {
            Ordering::Equal => return true,
            Ordering::Greater => c -= 1, // everything below is larger still
            Ordering::Less => r += 1,    // everything left is smaller still
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spiral() {
        let m = [vec![1, 2, 3, 4], vec![5, 6, 7, 8], vec![9, 10, 11, 12]];
        assert_eq!(spiral_order(&m), [1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]);
        assert_eq!(spiral_order(&[vec![1], vec![2], vec![3]]), [1, 2, 3]);
    }

    #[test]
    fn in_place_edits() {
        let mut m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        rotate(&mut m);
        assert_eq!(m, [[7, 4, 1], [8, 5, 2], [9, 6, 3]]);
        let mut m = vec![vec![0, 1, 2, 0], vec![3, 4, 5, 2], vec![1, 3, 1, 5]];
        set_zeroes(&mut m);
        assert_eq!(m, [[0, 0, 0, 0], [0, 4, 5, 0], [0, 3, 1, 0]]);
    }

    #[test]
    fn staircase() {
        let m = [
            vec![1, 4, 7, 11],
            vec![2, 5, 8, 12],
            vec![3, 6, 9, 16],
            vec![10, 13, 14, 17],
        ];
        assert!(search_sorted(&m, 5));
        assert!(!search_sorted(&m, 15));
    }
}
