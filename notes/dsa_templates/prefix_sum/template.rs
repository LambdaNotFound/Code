//! Prefix sums and their inverse, the difference array.
//!
//! With prefix[i] the sum of the first i elements, any range sum is one
//! subtraction, and "a subarray ending here with property P" becomes "an
//! earlier prefix with a matching value", found with a `HashMap`. Lines
//! marked SLOT change from problem to problem.

use std::collections::HashMap;

/// Inclusive range sums in O(1); prefix has a leading 0. 303, 1480.
pub struct NumArray {
    prefix: Vec<i32>,
}

impl NumArray {
    pub fn new(nums: &[i32]) -> Self {
        let mut prefix = Vec::with_capacity(nums.len() + 1);
        prefix.push(0);
        for &x in nums {
            prefix.push(prefix[prefix.len() - 1] + x);
        }
        Self { prefix }
    }

    pub fn sum_range(&self, left: usize, right: usize) -> i32 {
        self.prefix[right + 1] - self.prefix[left]
    }
}

/// Rectangle sums in O(1) by inclusion-exclusion. 304, 1314.
pub struct NumMatrix {
    p: Vec<Vec<i32>>, // p[r][c] = sum of m[0..r][0..c]
}

impl NumMatrix {
    pub fn new(m: &[Vec<i32>]) -> Self {
        let mut p = vec![vec![0; m[0].len() + 1]; m.len() + 1];
        for (r, row) in m.iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                p[r + 1][c + 1] = v + p[r][c + 1] + p[r + 1][c] - p[r][c];
            }
        }
        Self { p }
    }

    pub fn sum_region(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> i32 {
        let p = &self.p;
        p[r2 + 1][c2 + 1] - p[r1][c2 + 1] - p[r2 + 1][c1] + p[r1][c1]
    }
}

/// Count subarrays summing to k via counts of earlier prefixes. 560, 930, 974, 437.
pub fn subarray_sum(nums: &[i32], k: i32) -> i32 {
    let mut seen: HashMap<i32, i32> = HashMap::from([(0, 1)]); // the empty prefix
    let (mut count, mut sum) = (0, 0);
    for &x in nums {
        sum += x;
        count += seen.get(&(sum - k)).copied().unwrap_or(0); // SLOT: partner prefix
        *seen.entry(sum).or_insert(0) += 1;
    }
    count
}

/// Longest subarray with equal 0s and 1s; first prefix length of each
/// balance. Storing lengths (0 for the empty prefix), not indices, avoids a
/// -1 sentinel in usize. 525, 325, 523.
pub fn find_max_length(nums: &[i32]) -> usize {
    let mut first: HashMap<i32, usize> = HashMap::from([(0, 0)]);
    let (mut best, mut balance) = (0, 0);
    for (i, &x) in nums.iter().enumerate() {
        balance += if x == 1 { 1 } else { -1 }; // SLOT: what the prefix tracks
        let j = *first.entry(balance).or_insert(i + 1);
        best = best.max(i + 1 - j);
    }
    best
}

/// Product of all other elements without division; prefix then suffix pass. 238.
pub fn product_except_self(nums: &[i32]) -> Vec<i32> {
    let mut out = vec![1; nums.len()];
    let mut left = 1;
    for (o, &x) in out.iter_mut().zip(nums) {
        *o = left;
        left *= x;
    }
    let mut right = 1;
    for (o, &x) in out.iter_mut().zip(nums).rev() {
        *o *= right;
        right *= x;
    }
    out
}

/// Apply [start, end, inc] updates with a difference array. 370, 1109, 1094.
pub fn range_add(n: usize, updates: &[[i32; 3]]) -> Vec<i32> {
    let mut diff = vec![0; n + 1];
    for &[start, end, inc] in updates {
        diff[start as usize] += inc;
        diff[end as usize + 1] -= inc;
    }
    diff.iter()
        .take(n)
        .scan(0, |run, &d| {
            *run += d;
            Some(*run)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_queries() {
        let a = NumArray::new(&[-2, 0, 3, -5, 2, -1]);
        assert_eq!(
            (a.sum_range(0, 2), a.sum_range(2, 5), a.sum_range(0, 5)),
            (1, -1, -3)
        );
        let m = NumMatrix::new(&[
            vec![3, 0, 1, 4, 2],
            vec![5, 6, 3, 2, 1],
            vec![1, 2, 0, 1, 5],
            vec![4, 1, 0, 1, 7],
            vec![1, 0, 3, 0, 5],
        ]);
        assert_eq!(m.sum_region(2, 1, 4, 3), 8);
        assert_eq!(m.sum_region(1, 1, 2, 2), 11);
        assert_eq!(m.sum_region(1, 2, 2, 4), 12);
    }

    #[test]
    fn prefix_maps() {
        assert_eq!(subarray_sum(&[1, 1, 1], 2), 2);
        assert_eq!(subarray_sum(&[1, 2, 3], 3), 2);
        assert_eq!(subarray_sum(&[1, -1, 0], 0), 3);
        assert_eq!(find_max_length(&[0, 1]), 2);
        assert_eq!(find_max_length(&[0, 1, 0]), 2);
        assert_eq!(find_max_length(&[0, 1, 1, 1, 1, 1, 0, 0, 0]), 6);
    }

    #[test]
    fn products_and_differences() {
        assert_eq!(product_except_self(&[1, 2, 3, 4]), [24, 12, 8, 6]);
        assert_eq!(product_except_self(&[-1, 1, 0, -3, 3]), [0, 0, 9, 0, 0]);
        assert_eq!(
            range_add(5, &[[1, 3, 2], [2, 4, 3], [0, 2, -2]]),
            [-2, 0, 3, 5, 3]
        );
    }
}
