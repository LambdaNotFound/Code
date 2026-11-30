pub struct Solution;

impl Solution {
    /**
     * 229. Majority Element II (variant: the array is sorted)
     *
     * Find all elements in a sorted array appearing more than n/3 times.
     * This does not solve 229 itself, whose array is not sorted.
     *
     * Follow-up: solve in better than O(n) time.
     *
     * At most 2 elements can appear more than n/3 times (pigeonhole). Each one
     * fills a run longer than n/3, so it must cover index n/3 or 2n/3. The
     * array is sorted, so equal candidates are neighbors and dedup removes one.
     *
     * Time: O(log n) Space: O(1)
     * translated from go/dsa/binary_search/lower_bound.go
     */
    pub fn majority_elements(arr: Vec<i32>) -> Vec<i32> {
        let n = arr.len();
        let mut result = vec![arr[n / 3], arr[2 * n / 3]];
        result.dedup();
        result.retain(|&val| {
            let lower = arr.partition_point(|&num| num < val);
            let upper = arr.partition_point(|&num| num <= val);
            upper - lower > n / 3
        });
        result
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn majority_elements() {
        let cases: &[(&[i32], &[i32])] = &[
            // same cases as Test_majorityElements in
            // go/dsa/binary_search/lower_bound_test.go
            (&[5], &[5]),
            (&[1, 2], &[1, 2]),
            (&[2, 2, 2, 2], &[2]),       // reported once
            (&[1, 2, 3], &[]),           // exactly a third is not enough
            (&[1, 1, 2, 2, 2, 3], &[2]), // 1 is exactly a third
            (&[1, 1, 1, 2, 3, 3, 3], &[1, 3]),
            (&[1, 2, 2, 3, 4], &[2]), // found only at index n/3
            (&[1, 2, 3, 3, 4], &[3]), // found only at index 2n/3
            (&[1, 2, 3, 4, 4, 4], &[4]),
            (&[1, 2, 3, 4, 5, 6], &[]),
            (&[-3, -3, -1, 0], &[-3]),
        ];
        for &(arr, want) in cases {
            assert_eq!(Solution::majority_elements(arr.to_vec()), want, "{arr:?}");
        }
    }
}
