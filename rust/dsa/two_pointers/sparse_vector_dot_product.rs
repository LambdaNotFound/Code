//! LeetCode 1570. Dot Product of Two Sparse Vectors, by merging index lists
//! and by a map

use std::collections::HashMap;

/**
 * 1570. Dot Product of Two Sparse Vectors
 *
 * Input:  vec1 (1×n), vec2 (1×n)
 * Output: single scalar
 *
 * result = Σ vec1[i] * vec2[i]
 *
 * Keep only the non-zero (index, value) pairs, in index order. The dot
 * product merges the two lists the way merge sort merges: equal indexes
 * multiply, and the smaller index steps forward.
 *
 * Time: O(n) to build, O(L1 + L2) per dot product, L = number of non-zeros
 * Space: O(L)
 * translated from go/dsa/two_pointers/sparse_vector_dot_product.go
 */
pub struct SparseVector {
    entries: Vec<(usize, i32)>, // only non-zero (idx, val) pairs
}

impl SparseVector {
    pub fn new(nums: Vec<i32>) -> Self {
        let entries = nums
            .into_iter()
            .enumerate()
            .filter(|&(_, val)| val != 0)
            .collect();
        Self { entries }
    }

    // dot product via two-pointer merge — O(L1 + L2)
    pub fn dot_product(&self, vec: SparseVector) -> i32 {
        let (a, b) = (&self.entries, &vec.entries);
        let (mut result, mut i, mut j) = (0, 0, 0);
        while i < a.len() && j < b.len() {
            let ((ia, va), (ib, vb)) = (a[i], b[j]);
            if ia == ib {
                result += va * vb;
                i += 1;
                j += 1;
            } else if ia < ib {
                i += 1;
            } else {
                j += 1;
            }
        }
        result
    }
}

// SparseVectorMap keeps the non-zeros in a map from index to value, and
// its dot product walks the smaller map, looking each index up in the
// other.
// Time: O(n) to build, O(min(L1, L2)) per dot product
// Space: O(L)
pub struct SparseVectorMap {
    non_zero: HashMap<usize, i32>, // idx → val
}

impl SparseVectorMap {
    pub fn new(nums: Vec<i32>) -> Self {
        let non_zero = nums
            .into_iter()
            .enumerate()
            .filter(|&(_, val)| val != 0)
            .collect();
        Self { non_zero }
    }

    pub fn dot_product(&self, vec: SparseVectorMap) -> i32 {
        let (mut a, mut b) = (&self.non_zero, &vec.non_zero);
        if a.len() > b.len() {
            (a, b) = (b, a); // always iterate the smaller map
        }
        a.iter()
            .map(|(idx, val)| val * b.get(idx).unwrap_or(&0))
            .sum()
    }
}

/**
 * Tests: the Go cases for both versions, a direct sum on random vectors,
 * and LeetCode's largest vectors.
 */
#[cfg(test)]
mod tests {
    use super::{SparseVector, SparseVectorMap};
    use crate::two_pointers::two_pointers::tests::Rng;

    fn dot_both(nums1: &[i32], nums2: &[i32]) -> (i32, i32) {
        let merged =
            SparseVector::new(nums1.to_vec()).dot_product(SparseVector::new(nums2.to_vec()));
        let map =
            SparseVectorMap::new(nums1.to_vec()).dot_product(SparseVectorMap::new(nums2.to_vec()));
        (merged, map)
    }

    #[test]
    fn dot_product() {
        // same cases as Test_dotProduct in go/dsa/two_pointers/sparse_vector_dot_product_test.go
        let cases: &[(&[i32], &[i32], i32)] = &[
            (&[1, 0, 0, 2, 3], &[0, 3, 0, 4, 0], 8),
            (&[0, 0, 0], &[1, 2, 3], 0),
            (&[1, 2, 3], &[0, 0, 0], 0),
            (&[1, 0], &[0, 1], 0),
            (&[5], &[3], 15),
            (&[1, 2, 3], &[4, 5, 6], 32),
            (&[-1, 0, 2], &[3, 0, -4], -11),
        ];
        for &(nums1, nums2, want) in cases {
            assert_eq!(
                dot_both(nums1, nums2),
                (want, want),
                "{nums1:?} · {nums2:?}"
            );
        }
    }

    #[test]
    fn dot_product_matches_brute() {
        let mut rng = Rng(0xBF58_476D_1CE4_E5B9);
        let check = |nums1: &[i32], nums2: &[i32]| {
            let want: i32 = nums1.iter().zip(nums2).map(|(a, b)| a * b).sum();
            assert_eq!(
                dot_both(nums1, nums2),
                (want, want),
                "{nums1:?} · {nums2:?}"
            );
        };
        for _ in 0..3000 {
            let n = rng.between(1, 10) as usize;
            check(&rng.ints(n, 0, 2), &rng.ints(n, 0, 2));
        }

        // LeetCode's limits: 10^5 entries in [0, 100], one dense and one sparse
        let dense = rng.ints(100000, 0, 100);
        let mut sparse = vec![0; 100000];
        for _ in 0..1000 {
            let i = rng.below(100000) as usize;
            sparse[i] = rng.between(0, 100) as i32;
        }
        check(&dense, &sparse);
        check(&dense, &dense);
    }
}
