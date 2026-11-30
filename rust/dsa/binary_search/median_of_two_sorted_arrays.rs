pub struct Solution;

impl Solution {
    /**
     * 4. Median of Two Sorted Arrays
     *
     * Binary search the smaller array for a partition, which fixes the
     * partition of the other one, until max of the left half <= min of the
     * right half.
     *
     * left half     | right half
     * ... left1     | right1 ...     nums1, split at i
     * ... left2     | right2 ...     nums2, split at j
     *
     * The partition is right when left1 <= right2 and left2 <= right1.
     * even: median = (max(left1, left2) + min(right1, right2)) / 2
     * odd:  median = max(left1, left2), as the left half has the extra element
     *
     * An empty side is i32::MIN on the left or i32::MAX on the right, so it
     * passes any comparison. The two halves are added as f64, because their
     * i32 sum could overflow.
     *
     * Time: O(log(min(m, n))) Space: O(1)
     * translated from go/dsa/binary_search/median_of_two_sorted_arrays.go
     */
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        let (nums1, nums2) = if nums1.len() > nums2.len() {
            (nums2, nums1)
        } else {
            (nums1, nums2)
        };
        if nums2.is_empty() {
            return 0.0; // both are empty
        }

        let (m, n) = (nums1.len(), nums2.len());
        let (mut low, mut high) = (0, m);
        while low <= high {
            let i = low + (high - low) / 2;
            let j = (m + n).div_ceil(2) - i; // rounding up puts an odd length's median on the left

            let left1 = nums1[..i].last().copied().unwrap_or(i32::MIN);
            let right1 = nums1.get(i).copied().unwrap_or(i32::MAX);
            let left2 = nums2[..j].last().copied().unwrap_or(i32::MIN);
            let right2 = nums2.get(j).copied().unwrap_or(i32::MAX);

            if left1 > right2 {
                high = i - 1; // left1 is a real value here, so i > 0
            } else if left2 > right1 {
                low = i + 1;
            } else if (m + n) % 2 == 0 {
                return (f64::from(left1.max(left2)) + f64::from(right1.min(right2))) / 2.0;
            } else {
                return f64::from(left1.max(left2));
            }
        }
        0.0
    }

    // Merge both arrays, then read the middle: O(m + n) time and space. Each
    // slice pattern splits off the first value, and the loop ends when either
    // slice is empty, so there are no indexes to track.
    pub fn find_median_sorted_arrays_merging(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        let mut merged = Vec::with_capacity(nums1.len() + nums2.len());
        let (mut a, mut b) = (&nums1[..], &nums2[..]);
        while let ([x, rest_a @ ..], [y, rest_b @ ..]) = (a, b) {
            if x < y {
                merged.push(*x);
                a = rest_a;
            } else {
                merged.push(*y);
                b = rest_b;
            }
        }
        merged.extend_from_slice(a); // at least one of these is empty
        merged.extend_from_slice(b);

        let mid = merged.len() / 2;
        if merged.is_empty() {
            0.0
        } else if merged.len() % 2 == 0 {
            (f64::from(merged[mid - 1]) + f64::from(merged[mid])) / 2.0
        } else {
            f64::from(merged[mid])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn find_median_sorted_arrays() {
        let cases: &[(&[i32], &[i32], f64)] = &[
            // same cases as Test_findMedianSortedArrays in
            // go/dsa/binary_search/median_of_two_sorted_arrays_test.go
            (&[1, 3], &[2], 2.0),
            (&[1, 2], &[3, 4], 2.5),
            (&[], &[2, 3], 2.5),
            (&[1, 2, 3], &[], 2.0),
            (&[1, 2, 3, 4, 5], &[100], 3.5),
            (&[-5, -3, -1], &[-2, 4, 6], -1.5),
            (&[1, 1], &[1, 1], 1.0),
            (&[1, 2], &[3, 4, 5], 3.0),
            (&[10, 20, 30], &[5, 6, 7], 8.5),
            (&[1, 5, 6, 7], &[2, 3, 4, 8], 4.5), // the search changes direction
            (&[1], &[2], 1.5),
            (&[3], &[1, 2, 4, 5], 3.0),
            (&[], &[], 0.0),
            // the sum of the two middle values does not fit in an i32
            (&[i32::MAX], &[i32::MAX], 2_147_483_647.0),
        ];
        for &(nums1, nums2, want) in cases {
            let got = Solution::find_median_sorted_arrays(nums1.to_vec(), nums2.to_vec());
            assert_eq!(got, want, "{nums1:?}, {nums2:?}");
            let got = Solution::find_median_sorted_arrays_merging(nums1.to_vec(), nums2.to_vec());
            assert_eq!(got, want, "merging: {nums1:?}, {nums2:?}");
        }
    }
}
