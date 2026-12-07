//! LeetCode heap problems: kth largest element

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /**
     * 215. Kth Largest Element in an Array
     *
     * Keep the k largest values seen in a min-heap, BinaryHeap of Reverse:
     * pushing a value and popping the smallest whenever it holds k + 1 leaves
     * the kth largest on top. divide_and_conquer/find_kth_largest.rs has the
     * O(n) quickselect.
     *
     * Time: O(n log k)
     * Space: O(k)
     * translated from go/dsa/heap/find_kth_largest.go
     */
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        let k = k as usize;
        let mut top = BinaryHeap::with_capacity(k + 1);
        for num in nums {
            top.push(Reverse(num));
            if top.len() > k {
                top.pop();
            }
        }
        top.peek().map_or(0, |&Reverse(num)| num)
    }
}

/**
 * Tests: Go's cases from go/dsa/heap/find_kth_largest_test.go, a check
 * against sorting, and LeetCode's longest array.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    #[test]
    fn find_kth_largest() {
        // same cases as Test_findKthLargest in go/dsa/heap/find_kth_largest_test.go
        let cases: [(&[i32], i32, i32); 8] = [
            (&[3, 2, 1, 5, 6, 4], 2, 5),
            (&[3, 2, 3, 1, 2, 4, 5, 5, 6], 4, 4),
            (&[1, 2, 3], 1, 3),
            (&[1, 2, 3], 3, 1),
            (&[5, 5, 5, 5], 2, 5),
            (&[-1, -2, -3], 1, -1),
            (&[7], 1, 7),
            (&[-5, 3, 0, -1, 2], 2, 2),
        ];
        for (nums, k, want) in cases {
            assert_eq!(
                Solution::find_kth_largest(nums.to_vec(), k),
                want,
                "{nums:?} k={k}"
            );
        }
    }

    #[test]
    fn find_kth_largest_matches_sorting() {
        let mut next = lcg(215);
        for _ in 0..200 {
            let nums: Vec<i32> = (0..1 + next(20)).map(|_| next(11) as i32 - 5).collect();
            let mut sorted = nums.clone();
            sorted.sort_unstable();
            for k in 1..=nums.len() {
                assert_eq!(
                    Solution::find_kth_largest(nums.clone(), k as i32),
                    sorted[nums.len() - k],
                    "{nums:?} k={k}"
                );
            }
        }
        let big: Vec<i32> = (0..100_000).map(|i| i % 20_001 - 10_000).collect(); // LeetCode's 10⁵ numbers
        assert_eq!(Solution::find_kth_largest(big, 1), 10_000);
    }
}
