//! LeetCode binary search problem: find k closest elements

pub struct Solution;

impl Solution {
    /**
     * 658. Find K Closest Elements
     *
     * Given a sorted array, return the k elements closest to x, in ascending
     * order. a is closer than b if |a - x| < |b - x|, or on a tie if a < b.
     *
     * Binary search on where the window starts, 0..n-k: the answer is k
     * adjacent elements. Compare the two elements that window mid and window
     * mid+1 don't share, arr[mid] and arr[mid+k]:
     *     arr[mid] farther from x -> no answer starts at or before mid
     *     otherwise, or on a tie  -> arr[mid] is at least as good, keep mid
     *
     *     arr = [1,2,3,4,5], k = 4, x = 3
     *     lo=0 hi=1, mid=0: 3-1 > 5-3 is false (a tie) -> hi=0, so [1,2,3,4]
     *
     * The distances stay signed. With absolute values, equal elements such as
     * [1,1,2,2,2,2,2,3,3], k = 3, x = 3 compare 1 with 1 and stop too far left.
     *
     * Time: O(log(n - k) + k), the k for the copy
     * Space: O(1) besides the result
     * translated from go/dsa/binary_search/find_k_closest_elements.go
     */
    pub fn find_closest_elements(arr: Vec<i32>, k: i32, x: i32) -> Vec<i32> {
        let k = k as usize;
        let (mut lo, mut hi) = (0, arr.len() - k);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if x - arr[mid] > arr[mid + k] - x {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        arr[lo..lo + k].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_closest_elements() {
        let cases = [
            (vec![1, 2, 3, 4, 5], 4, 3, vec![1, 2, 3, 4]), // example 1, a tie
            (vec![1, 1, 2, 3, 4, 5], 4, -1, vec![1, 1, 2, 3]), // example 2
            (vec![1, 2, 3, 4, 5], 2, 9, vec![4, 5]),       // x right of the array
            (vec![1, 2, 3], 3, 100, vec![1, 2, 3]),        // k is the whole array
            (vec![5], 1, 0, vec![5]),
            (vec![0, 1, 50, 51], 2, 26, vec![1, 50]), // a gap, where 1 ties with 51
            // equal elements need signed distances
            (vec![1, 1, 2, 2, 2, 2, 2, 3, 3], 3, 3, vec![2, 3, 3]),
        ];
        for (arr, k, x, expected) in cases {
            let name = format!("{arr:?} k={k} x={x}");
            assert_eq!(
                Solution::find_closest_elements(arr, k, x),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    fn find_closest_elements_matches_sorting() {
        let mut state: u64 = 658;
        let mut below = |n: i32| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 33) % n as u64) as i32
        };
        for _ in 0..5000 {
            // A small range of values, so many elements repeat.
            let n = 1 + below(10);
            let mut arr: Vec<i32> = (0..n).map(|_| below(12) - 4).collect();
            arr.sort_unstable();
            let (k, x) = (1 + below(n), below(18) - 7);

            let mut expected = arr.clone();
            expected.sort_by_key(|&a| ((a - x).abs(), a));
            expected.truncate(k as usize);
            expected.sort_unstable();
            assert_eq!(
                Solution::find_closest_elements(arr.clone(), k, x),
                expected,
                "{arr:?} k={k} x={x}"
            );
        }
    }
}
