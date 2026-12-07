//! LeetCode divide and conquer problems: kth largest element

use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

pub struct Solution;

impl Solution {
    /**
     * 215. Kth Largest Element in an Array
     *
     * Given an integer array nums and an integer k, return the kth largest
     * element in the array: the kth largest in sorted order, not the kth
     * distinct element.
     *
     * Quickselect: partition around a pivot, then keep only the side that holds
     * the answer. The pivot is random and the partition splits three ways, so
     * neither sorted input nor a run of equal values forces the worst case.
     * std has no random numbers, so a xorshift generator seeded from the
     * random keys std gives each HashMap picks the pivots.
     *
     * Time: O(n) expected; the O(n²) worst case needs every random pivot to be
     * an extreme of its range
     * Space: O(1), in place
     * translated from go/dsa/divide_and_conquer/find_kth_largest.go
     */
    pub fn find_kth_largest(mut nums: Vec<i32>, k: i32) -> i32 {
        let target = nums.len() - k as usize; // kth largest = (n-k)th smallest, 0-indexed
        let (mut left, mut right) = (0, nums.len() - 1);
        let mut seed = RandomState::new().hash_one(0) | 1;
        loop {
            let (lt, gt) = Self::partition(&mut nums, left, right, &mut seed);
            if target < lt {
                right = lt - 1; // target is to the left
            } else if target > gt {
                left = gt + 1; // target is to the right
            } else {
                return nums[target]; // inside the block of values equal to the pivot
            }
        }
    }

    // find_kth_largest_alt: the same quickselect, counting ranks from the
    // largest (1-indexed) instead of turning k into an index from the left.
    // Index i holds rank n-i, so the pivot block [lt, gt] holds ranks n-gt
    // through n-lt.
    pub fn find_kth_largest_alt(mut nums: Vec<i32>, k: i32) -> i32 {
        let (n, k) = (nums.len(), k as usize);
        let (mut left, mut right) = (0, n - 1);
        let mut seed = RandomState::new().hash_one(0) | 1;
        loop {
            let (lt, gt) = Self::partition(&mut nums, left, right, &mut seed);
            if k < n - gt {
                left = gt + 1; // need something larger, go right
            } else if k > n - lt {
                right = lt - 1; // need something smaller, go left
            } else {
                return nums[lt];
            }
        }
    }

    // find_kth_largest_select_nth: the standard library's own quickselect.
    // select_nth_unstable moves the value that belongs at an index there, with
    // nothing larger before it and nothing smaller after it. Its docs promise
    // O(n) on every input: it falls back to median of medians when its pivots
    // go badly.
    // Time: O(n)
    // Space: O(1)
    pub fn find_kth_largest_select_nth(mut nums: Vec<i32>, k: i32) -> i32 {
        let target = nums.len() - k as usize;
        *nums.select_nth_unstable(target).1
    }

    /// Rearranges nums[left..=right] around a random pivot into three blocks,
    /// less than it, equal to it and greater than it (the Dutch national
    /// flag), and returns the bounds [lt, gt] of the equal block.
    fn partition(nums: &mut [i32], left: usize, right: usize, seed: &mut u64) -> (usize, usize) {
        let pivot = nums[left + Self::random_below(seed, right - left + 1)];
        // nums[left..lt] < pivot, nums[lt..i] == pivot, nums[above..=right] > pivot;
        // `above` is one past the unexamined part, so it never drops below 0
        let (mut lt, mut i, mut above) = (left, left, right + 1);
        while i < above {
            match nums[i].cmp(&pivot) {
                Ordering::Less => {
                    nums.swap(lt, i);
                    lt += 1;
                    i += 1;
                }
                Ordering::Greater => {
                    above -= 1;
                    nums.swap(i, above); // the value swapped in is not examined yet
                }
                Ordering::Equal => i += 1,
            }
        }
        (lt, above - 1)
    }

    /// xorshift64: a number below n from the state, which must not be 0.
    fn random_below(state: &mut u64, n: usize) -> usize {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state % n as u64) as usize
    }
}

/**
 * Tests: Go's cases from go/dsa/divide_and_conquer/find_kth_largest_test.go,
 * run on every version, plus LeetCode's largest input, random checks against
 * sorting, and the partition's three blocks.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type FindKth = fn(Vec<i32>, i32) -> i32;

    const VERSIONS: [(&str, FindKth); 3] = [
        ("target_index", Solution::find_kth_largest),
        ("rank_from_top", Solution::find_kth_largest_alt),
        ("select_nth", Solution::find_kth_largest_select_nth),
    ];

    /// A deterministic stream of numbers below n, so failures reproduce.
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
        // same cases as Test_findKthLargest in go/dsa/divide_and_conquer/find_kth_largest_test.go
        let cases: [(&[i32], i32, i32); 10] = [
            (&[3, 2, 1, 5, 6, 4], 2, 5),          // LeetCode example 1
            (&[3, 2, 3, 1, 2, 4, 5, 5, 6], 4, 4), // LeetCode example 2
            (&[3, 2, 1, 5, 6, 4], 1, 6),          // k = 1: the largest
            (&[5, 3, 1, 2, 4], 5, 1),             // k = n: the smallest
            (&[1, 2, 3, 4, 5], 2, 4),             // already sorted
            (&[5, 4, 3, 2, 1], 3, 3),             // reverse sorted
            (&[7, 7, 7], 2, 7),                   // all the same
            (&[3, 1, 2, 3, 4, 3], 3, 3),          // scattered duplicates
            (&[-10_000, 10_000, -1, 0], 3, -1),   // LeetCode's value bounds
            (&[42], 1, 42),
        ];
        for (name, find) in VERSIONS {
            for (nums, k, want) in cases {
                assert_eq!(find(nums.to_vec(), k), want, "{name}: {nums:?} k={k}");
            }
        }
    }

    #[test]
    fn find_kth_largest_largest_inputs() {
        // LeetCode's largest input: 10⁵ values in [-10⁴, 10⁴], sorted with five
        // copies of each, and all equal; the inputs that took seconds in Go with
        // a last-element pivot and a two-way split
        let n = 100_000;
        let ascending: Vec<i32> = (0..n).map(|i| i / 5 - 10_000).collect();
        for (name, find) in VERSIONS {
            assert_eq!(find(ascending.clone(), n), -10_000, "{name}");
            assert_eq!(find(ascending.clone(), 1), 9_999, "{name}");
            assert_eq!(find(ascending.clone(), n / 2), 0, "{name}");
            assert_eq!(find(vec![7; n as usize], n / 2), 7, "{name}");
        }
    }

    #[test]
    fn find_kth_largest_matches_sorting() {
        let mut next = lcg(215);
        for _ in 0..200 {
            let nums: Vec<i32> = (0..1 + next(30)).map(|_| next(11) as i32 - 5).collect();
            let mut ascending = nums.clone();
            ascending.sort_unstable();
            for k in 1..=nums.len() {
                let want = ascending[nums.len() - k];
                for (name, find) in VERSIONS {
                    assert_eq!(find(nums.clone(), k as i32), want, "{name}: {nums:?} k={k}");
                }
            }
        }
    }

    #[test]
    fn partition_three_blocks() {
        // below lt every value is less than the pivot, [lt, gt] holds only the
        // pivot, above gt every value is greater, the range keeps its values,
        // and nothing outside it moves
        let mut next = lcg(48);
        let mut seed = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..500 {
            let before: Vec<i32> = (0..1 + next(20)).map(|_| next(7) as i32).collect();
            let left = next(before.len() as u64) as usize;
            let right = left + next((before.len() - left) as u64) as usize;

            let mut arr = before.clone();
            let (lt, gt) = Solution::partition(&mut arr, left, right, &mut seed);

            assert!(
                left <= lt && lt <= gt && gt <= right,
                "{lt}..{gt} in {left}..{right}"
            );
            let pivot = arr[lt];
            assert!(arr[left..lt].iter().all(|&v| v < pivot), "{arr:?}");
            assert!(arr[lt..=gt].iter().all(|&v| v == pivot), "{arr:?}");
            assert!(arr[gt + 1..=right].iter().all(|&v| v > pivot), "{arr:?}");
            assert_eq!(arr[..left], before[..left]);
            assert_eq!(arr[right + 1..], before[right + 1..]);
            let (mut got, mut want) = (arr[left..=right].to_vec(), before[left..=right].to_vec());
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want, "the range keeps its values");
        }
    }
}
