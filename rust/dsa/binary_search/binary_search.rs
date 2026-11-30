//! Binary search on sorted slices
//!
//! `partition_point` is Go's `sort.Search` with the condition reversed: it
//! takes a test that is true for a prefix, and returns that prefix's length.
//!
//! ```text
//! Lower bound, the first index where nums[i] >= target:
//!     nums.partition_point(|&num| num < target)
//! Upper bound, the first index where nums[i] > target:
//!     nums.partition_point(|&num| num <= target)
//! ```
//!
//! For a rotated sorted array, compare `nums[mid]` with the last value in
//! range to determine which half is sorted.
//!
//! Indexes are `usize`, so `right = mid - 1` would panic (or wrap, in release
//! builds) when `mid` is 0. The exact-match searches keep `right` exclusive and
//! set `right = mid`, so there is nothing to subtract. The last value in range
//! is then `nums[right - 1]`, which is safe while `left < right`. With two
//! values left, `mid` is already the last index, unlike with an inclusive
//! `right`. So 33 and 81 must also handle `nums[mid]` being the last value.

use std::cmp::Ordering;

pub struct Solution;

impl Solution {
    /**
     * 33. Search in Rotated Sorted Array
     *
     * Time: O(log n) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut left, mut right) = (0, nums.len());
        while left < right {
            let mid = left + (right - left) / 2;
            let last = nums[right - 1];
            if nums[mid] == target {
                return mid as i32;
            }

            if nums[mid] <= last {
                // right half sorted; <= because mid can be the last index
                if nums[mid] < target && target <= last {
                    left = mid + 1;
                } else {
                    right = mid;
                }
            } else if nums[left] <= target && target < nums[mid] {
                right = mid; // left half sorted, and it can hold target
            } else {
                left = mid + 1;
            }
        }
        -1
    }

    /**
     * 81. Search in Rotated Sorted Array II
     *     (not necessarily with distinct values)
     *
     * When nums[mid] equals the last value, neither is the target, so the last
     * one can be dropped. That removes only one element.
     *
     * Time: O(log n), but O(n) when nearly all values are equal. Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn search_with_duplicates(nums: Vec<i32>, target: i32) -> bool {
        let (mut left, mut right) = (0, nums.len());
        while left < right {
            let mid = left + (right - left) / 2;
            let last = nums[right - 1];
            if nums[mid] == target {
                return true;
            }

            match nums[mid].cmp(&last) {
                // right half sorted
                Ordering::Less if nums[mid] < target && target <= last => left = mid + 1,
                Ordering::Less => right = mid,
                Ordering::Equal => right -= 1, // safely shrink from the right
                // left half sorted
                Ordering::Greater if nums[left] <= target && target < nums[mid] => right = mid,
                Ordering::Greater => left = mid + 1,
            }
        }
        false
    }

    /**
     * 153. Find Minimum in Rotated Sorted Array
     *
     * Time: O(log n) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let (mut left, mut right) = (0, nums.len() - 1);
        while left < right {
            let mid = left + (right - left) / 2;
            if nums[mid] < nums[right] {
                right = mid; // min is in [left, mid]
            } else {
                left = mid + 1; // min is in (mid, right]
            }
        }
        nums[left]
    }

    /**
     * 154. Find Minimum in Rotated Sorted Array II
     *      (not necessarily with distinct values)
     *
     * When nums[mid] == nums[right], dropping nums[right] is safe: nums[mid]
     * has the same value and is still in range.
     *
     * Time: O(log n), but O(n) when nearly all values are equal. Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn find_min_with_duplicates(nums: Vec<i32>) -> i32 {
        let (mut left, mut right) = (0, nums.len() - 1);
        while left < right {
            let mid = left + (right - left) / 2;
            match nums[mid].cmp(&nums[right]) {
                Ordering::Less => right = mid, // min is in [left, mid]
                Ordering::Equal => right -= 1,
                Ordering::Greater => left = mid + 1, // min is in (mid, right]
            }
        }
        nums[left]
    }

    /**
     * 34. Find First and Last Position of Element in Sorted Array
     *
     * first is the lower bound, and last is one before the upper bound.
     *
     * Time: O(log n) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let (mut first, mut last) = (-1, -1);

        let (mut left, mut right) = (0, nums.len()); // [0, len)
        while left < right {
            let mid = left + (right - left) / 2;
            if nums[mid] < target {
                left = mid + 1; // lower bound: left is the first element >= target
            } else {
                right = mid;
            }
        }
        if nums.get(left) == Some(&target) {
            first = left as i32;
        }

        let (mut left, mut right) = (0, nums.len());
        while left < right {
            let mid = left + (right - left) / 2;
            if nums[mid] <= target {
                left = mid + 1; // upper bound: left is the first element > target
            } else {
                right = mid;
            }
        }
        if nums[..left].last() == Some(&target) {
            last = left as i32 - 1;
        }

        vec![first, last]
    }

    // The same two bounds from the standard library. They are equal exactly
    // when the target is missing, so one comparison covers every such case.
    pub fn search_range_partition_point(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let lower = nums.partition_point(|&num| num < target);
        let upper = nums.partition_point(|&num| num <= target);
        if lower < upper {
            vec![lower as i32, upper as i32 - 1]
        } else {
            vec![-1, -1]
        }
    }

    /**
     * 278. First Bad Version
     *
     * LeetCode provides the API as a method, self.isBadVersion(version), and
     * the solution takes &self. Here the API is a closure parameter, so each
     * test can pass its own.
     *
     * Time: O(log n) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn first_bad_version(n: i32, is_bad_version: impl Fn(i32) -> bool) -> i32 {
        let (mut left, mut right) = (1, n); // versions are numbered from 1
        while left < right {
            let mid = left + (right - left) / 2; // left + right could overflow i32
            if is_bad_version(mid) {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left
    }

    /**
     * 704. Binary Search
     *
     * The standard library has this as nums.binary_search(&target), which
     * returns Ok(index), or Err(where to insert it).
     *
     * Time: O(log n) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn binary_search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut left, mut right) = (0, nums.len());
        while left < right {
            let mid = left + (right - left) / 2;
            match nums[mid].cmp(&target) {
                Ordering::Equal => return mid as i32,
                Ordering::Less => left = mid + 1,
                Ordering::Greater => right = mid,
            }
        }
        -1
    }

    /**
     * 74. Search a 2D Matrix
     *
     * Read row by row, the matrix is one sorted array of m * n values.
     *
     * Time: O(log(m * n)) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let (m, n) = (matrix.len(), matrix[0].len());
        let (mut left, mut right) = (0, m * n);
        while left < right {
            let mid = left + (right - left) / 2;
            match matrix[mid / n][mid % n].cmp(&target) {
                Ordering::Equal => return true,
                Ordering::Less => left = mid + 1,
                Ordering::Greater => right = mid,
            }
        }
        false
    }

    /**
     * 240. Search a 2D Matrix II
     *
     * Integers in each row are sorted in ascending from left to right.
     * Integers in each column are sorted in ascending from top to bottom.
     *
     * Start at the top-right: everything to the left is smaller and everything
     * below is larger, so each comparison rules out a whole column or row. end
     * is one past the current column, so it can reach 0 without underflowing.
     *
     * Time: O(m + n) Space: O(1)
     * translated from go/dsa/binary_search/binary_search.go
     */
    pub fn search_matrix2(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let mut row = 0;
        let mut end = matrix.first().map_or(0, Vec::len);
        while row < matrix.len() && end > 0 {
            match matrix[row][end - 1].cmp(&target) {
                Ordering::Equal => return true,
                Ordering::Greater => end -= 1,
                Ordering::Less => row += 1,
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    type Nums = &'static [i32];
    type Matrix = &'static [&'static [i32]];

    fn owned(matrix: Matrix) -> Vec<Vec<i32>> {
        matrix.iter().map(|row| row.to_vec()).collect()
    }

    #[test]
    fn search() {
        let cases: &[(Nums, i32, i32)] = &[
            // same cases as Test_bsearchRotatedSortedArray in
            // go/dsa/binary_search/binary_search_test.go
            (&[4, 5, 6, 7, 0, 1, 2], 0, 4),
            (&[4, 5, 6, 7, 0, 1, 2], 3, -1),
            (&[1], 0, -1),
            (&[4, 5, 6, 7, 0, 1, 2], 6, 2),
            (&[3, 1], 1, 1),
            (&[1, 2, 3, 4, 5], 3, 2),
            (&[5], 5, 0),
            (&[4, 5, 6, 7, 0, 1, 2], 4, 0),
            (&[4, 5, 6, 7, 0, 1, 2], 2, 6),
            (&[2, 0], 2, 0), // two values, target first
            (&[6, 0, 2, 4], 6, 0),
            (&[], 3, -1),
        ];
        for &(nums, target, want) in cases {
            let got = Solution::search(nums.to_vec(), target);
            assert_eq!(got, want, "{target} in {nums:?}");
        }
    }

    #[test]
    fn search_with_duplicates() {
        let cases: &[(Nums, i32, bool)] = &[
            // same cases as Test_searchRotatedSortedArrayII in
            // go/dsa/binary_search/rotated_and_matrix_test.go
            (&[2, 5, 6, 0, 0, 1, 2], 0, true),
            (&[2, 5, 6, 0, 0, 1, 2], 3, false),
            (&[1, 0, 1, 1, 1], 0, true),
            (&[2, 2, 2, 2], 2, true),
            (&[2, 2, 2, 2], 3, false),
            (&[5], 5, true),
            (&[5], 3, false),
            (&[1, 2, 3, 4, 5], 4, true),
            (&[3, 1, 1], 3, true),
            (&[3, 4, 5, 1, 2], 4, true),
            (&[3, 4, 5, 1, 2], 1, true),
            (&[3, 4, 5, 1, 2], 6, false),
            (&[1, 2, 0], 1, true),    // target is first
            (&[0, 0, 1, 0], 1, true), // shrinks right by only one
            (&[], 3, false),
        ];
        for &(nums, target, want) in cases {
            let got = Solution::search_with_duplicates(nums.to_vec(), target);
            assert_eq!(got, want, "{target} in {nums:?}");
        }
    }

    #[test]
    fn find_min() {
        let distinct: &[(Nums, i32)] = &[
            // same cases as Test_findMinInRotatedSortedArray in
            // go/dsa/binary_search/rotated_and_matrix_test.go
            (&[3, 4, 5, 1, 2], 1),
            (&[4, 5, 6, 7, 0, 1, 2], 0),
            (&[11, 13, 15, 17], 11),
            (&[1], 1),
            (&[2, 1], 1),
            (&[1, 2], 1),
            (&[2, 3, 4, 5, 1], 1),
        ];
        for &(nums, want) in distinct {
            assert_eq!(Solution::find_min(nums.to_vec()), want, "{nums:?}");
            let got = Solution::find_min_with_duplicates(nums.to_vec());
            assert_eq!(got, want, "{nums:?}");
        }

        let duplicates: &[(Nums, i32)] = &[
            // same cases as Test_findMinInRotatedSortedArrayII
            (&[2, 2, 2, 0, 1], 0),
            (&[1, 1, 1, 1], 1),
            (&[1, 3, 3], 1),
            (&[3, 1, 3, 3, 3], 1),
            (&[1, 1, 0, 1], 0), // shrinks right by only one
        ];
        for &(nums, want) in duplicates {
            let got = Solution::find_min_with_duplicates(nums.to_vec());
            assert_eq!(got, want, "{nums:?}");
        }
    }

    #[test]
    fn search_range() {
        let cases: &[(Nums, i32, [i32; 2])] = &[
            // same cases as Test_searchRange and Test_searchRangeSearch in
            // go/dsa/binary_search/binary_search_test.go
            (&[5, 7, 7, 8, 8, 10], 8, [3, 4]),
            (&[5, 7, 7, 8, 8, 10], 6, [-1, -1]),
            (&[], 8, [-1, -1]),
            (&[1, 2, 3, 4, 5], 3, [2, 2]),
            (&[2, 2, 2, 2], 2, [0, 3]),
            (&[1, 1, 2, 3], 1, [0, 1]),
            (&[1, 2, 3, 3], 3, [2, 3]),
            (&[5], 5, [0, 0]),
            (&[5], 6, [-1, -1]),
            (&[5], 4, [-1, -1]), // smaller than every element
        ];
        for &(nums, target, want) in cases {
            let got = Solution::search_range(nums.to_vec(), target);
            assert_eq!(got, want, "{target} in {nums:?}");
            let got = Solution::search_range_partition_point(nums.to_vec(), target);
            assert_eq!(got, want, "{target} in {nums:?}");
        }
    }

    #[test]
    fn first_bad_version() {
        let cases = [
            // same cases as Test_firstBadVersion in
            // go/dsa/binary_search/binary_search_test.go
            (5, 4),
            (5, 3), // the first version checked
            (1, 1),
            (2, 1),
            (2, 2),
            (100, 1),
            (100, 100),
            (i32::MAX, 1_702_766_719),
            (i32::MAX, i32::MAX),
        ];
        for (n, first_bad) in cases {
            let got = Solution::first_bad_version(n, |version| {
                assert!((1..=n).contains(&version), "{version} does not exist");
                version >= first_bad
            });
            assert_eq!(got, first_bad, "n = {n}");
        }
    }

    #[test]
    fn binary_search() {
        let cases: &[(Nums, i32, i32)] = &[
            // same cases as Test_binarySearch in
            // go/dsa/binary_search/binary_search_test.go
            (&[-1, 0, 3, 5, 9, 12], 9, 4),
            (&[-1, 0, 3, 5, 9, 12], 2, -1),
            (&[1, 2, 3, 4, 5], 1, 0),
            (&[1, 2, 3, 4, 5], 5, 4),
            (&[7], 7, 0),
            (&[7], 3, -1),
            (&[-5, -3, -1, 0, 2], -3, 1),
        ];
        for &(nums, target, want) in cases {
            let got = Solution::binary_search(nums.to_vec(), target);
            assert_eq!(got, want, "{target} in {nums:?}");
        }
    }

    #[test]
    fn search_matrix() {
        const MATRIX: Matrix = &[&[1, 3, 5, 7], &[10, 11, 16, 20], &[23, 30, 34, 60]];
        let cases: &[(Matrix, i32, bool)] = &[
            // same cases as Test_searchMatrix in
            // go/dsa/binary_search/rotated_and_matrix_test.go
            (MATRIX, 3, true),
            (MATRIX, 13, false),
            (&[&[1]], 1, true),
            (&[&[1]], 2, false),
            (&[&[1, 3, 5], &[7, 9, 11]], 11, true),
            (&[&[1, 3, 5], &[7, 9, 11]], 1, true),
            (&[&[5, 10], &[15, 20]], 3, false),
            (&[&[5, 10], &[15, 20]], 25, false),
        ];
        for &(matrix, target, want) in cases {
            let got = Solution::search_matrix(owned(matrix), target);
            assert_eq!(got, want, "{target} in {matrix:?}");
        }
    }

    #[test]
    fn search_matrix2() {
        const MATRIX: Matrix = &[
            &[1, 4, 7, 11, 15],
            &[2, 5, 8, 12, 19],
            &[3, 6, 9, 16, 22],
            &[10, 13, 14, 17, 24],
            &[18, 21, 23, 26, 30],
        ];
        const NINE: Matrix = &[&[1, 2, 3], &[4, 5, 6], &[7, 8, 9]];
        let cases: &[(Matrix, i32, bool)] = &[
            // same cases as Test_searchMatrix2 in
            // go/dsa/binary_search/rotated_and_matrix_test.go
            (MATRIX, 5, true),
            (MATRIX, 20, false),
            (&[&[5]], 5, true),
            (&[&[5]], 3, false),
            (NINE, 3, true),
            (NINE, 7, true),
            (&[], 1, false),
            (&[&[]], 1, false),
        ];
        for &(matrix, target, want) in cases {
            let got = Solution::search_matrix2(owned(matrix), target);
            assert_eq!(got, want, "{target} in {matrix:?}");
        }
    }
}
