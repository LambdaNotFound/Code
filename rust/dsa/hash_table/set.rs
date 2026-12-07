//! LeetCode hash table problems: longest consecutive sequence, contains duplicate

use std::collections::HashSet;

pub struct Solution;

impl Solution {
    /**
     * 128. Longest Consecutive Sequence
     *
     * Hash Set: only a number with no num - 1 in the set starts a run, so each
     * run is walked once, from its start, and every number is visited a
     * constant number of times overall. LeetCode's values stay within ±10⁹,
     * so num ± 1 can't overflow.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/hash_table/set.go
     */
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let set: HashSet<i32> = nums.into_iter().collect();
        set.iter()
            .filter(|&&num| !set.contains(&(num - 1))) // only start a run from its smallest number
            .map(|&num| (num..).take_while(|n| set.contains(n)).count() as i32)
            .max()
            .unwrap_or(0)
    }

    /**
     * 217. Contains Duplicate
     *
     * HashSet::insert returns false for a value already present, so the first
     * repeat stops the scan, as Go's loop does.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/hash_table/set.go
     */
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        let mut seen = HashSet::with_capacity(nums.len());
        !nums.into_iter().all(|num| seen.insert(num))
    }
}

/**
 * Tests: Go's cases from go/dsa/hash_table/set_test.go, a check of 128
 * against sorting, and LeetCode's longest input.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_consecutive() {
        // same cases as Test_longestConsecutive in go/dsa/hash_table/set_test.go
        let cases: [(&[i32], i32); 8] = [
            (&[100, 4, 200, 1, 3, 2], 4),
            (&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1], 9),
            (&[], 0),
            (&[5], 1),
            (&[3, 3, 3], 1),
            (&[10, 20, 30], 1),
            (&[-3, -2, -1, 0, 1], 5),
            (&[1, 2, 3, 10, 11, 12, 13], 4),
        ];
        for (nums, want) in cases {
            assert_eq!(
                Solution::longest_consecutive(nums.to_vec()),
                want,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn longest_consecutive_matches_sorting() {
        let mut state: u64 = 128;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let nums: Vec<i32> = (0..next(25)).map(|_| next(31) as i32 - 15).collect();
            let mut sorted = nums.clone();
            sorted.sort_unstable();
            sorted.dedup();
            let (mut best, mut run) = (0, 0);
            for (i, &num) in sorted.iter().enumerate() {
                run = if i > 0 && num == sorted[i - 1] + 1 {
                    run + 1
                } else {
                    1
                };
                best = best.max(run);
            }
            assert_eq!(
                Solution::longest_consecutive(nums.clone()),
                best,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn contains_duplicate() {
        // same cases as TestContainsDuplicate in go/dsa/hash_table/set_test.go
        let cases: [(&[i32], bool); 7] = [
            (&[], false),
            (&[1], false),
            (&[1, 2], false),
            (&[1, 1], true),
            (&[1, 2, 3, 4, 5], false),
            (&[1, 2, 3, 4, 2], true),
            (&[7, 7, 7, 7], true),
        ];
        for (nums, want) in cases {
            assert_eq!(
                Solution::contains_duplicate(nums.to_vec()),
                want,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn set_largest_inputs() {
        // LeetCode's 10⁵ numbers: one run of 50,000 among values 3 apart, and
        // the extremes, ±10⁹, which num ± 1 must not overflow on
        let mut nums: Vec<i32> = (0..50_000).flat_map(|i| [i, 1_000_000 + 3 * i]).collect();
        nums.extend([1_000_000_000, -1_000_000_000]);
        assert_eq!(Solution::longest_consecutive(nums.clone()), 50_000);
        assert!(!Solution::contains_duplicate(nums.clone()));
        nums.push(42);
        assert!(Solution::contains_duplicate(nums));
    }
}
