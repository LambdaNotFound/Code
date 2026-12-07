//! LeetCode DP problems: maximum subarray and product, partition equal subset
//! sum, and target sum
//!
//! 0/1 Knapsack, Unbounded Knapsack
//!
//! Loop Direction   Behavior
//! Forward (i++)    Reuses numbers (like "unlimited" items, a.k.a. unbounded knapsack)
//! Backward (i--)   Uses each number once, which is what we want for 0/1 knapsack

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 53. Maximum Subarray
     *
     * Given an integer array nums, find the subarray with the largest sum, and return its sum.
     *
     * Kadane's algorithm
     *
     * DynamicProgramming, Time: O(n), Space: O(1)
     *     dp[i] stores the maximum subarray ending at i
     *     dp[i] = max(nums[i],    ← start fresh at current element
     *             dp[i-1]+nums[i] ← extend previous subarray)
     * translated from go/dsa/dp/knapsack.go
     */
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let (mut best, mut prev) = (nums[0], nums[0]);
        for &num in &nums[1..] {
            prev = num.max(prev + num);
            best = best.max(prev);
        }
        best
    }

    // max_sub_array_alt: Kadane's with the whole dp vector kept instead of the
    // previous entry only.
    // Time: O(n)
    // Space: O(n)
    pub fn max_sub_array_alt(nums: Vec<i32>) -> i32 {
        let mut dp = nums.clone();
        for i in 1..nums.len() {
            dp[i] = nums[i].max(dp[i - 1] + nums[i]);
        }
        dp.into_iter().max().unwrap_or(0)
    }

    /**
     * 152. Maximum Product Subarray
     *
     * DynamicProgramming, Time: O(n), Space: O(1)
     *     max[i] stores the maximum product subarray ending at i
     *     max[i] = preMax[i - 1] * nums[i] OR
     *              preMin[i - 1] * nums[i] OR
     *              nums[i]
     * A negative number swaps the two, which is why the minimum is kept too.
     * LeetCode promises every subarray's product fits in 32 bits, and each
     * product here is one.
     * translated from go/dsa/dp/knapsack.go
     */
    pub fn max_product(nums: Vec<i32>) -> i32 {
        let (mut best, mut lo, mut hi) = (nums[0], nums[0], nums[0]);
        for &num in &nums[1..] {
            let candidates = [lo * num, hi * num, num];
            lo = candidates.into_iter().min().unwrap_or(num);
            hi = candidates.into_iter().max().unwrap_or(num);
            best = best.max(hi);
        }
        best
    }

    /**
     * 416. Partition Equal Subset Sum
     *
     * Given an integer array nums, return true if you can partition the
     * array into two subsets such that the sum of the elements in both subsets is equal or false otherwise
     *
     * DynamicProgramming, Time: O(n * sum), Space: O(sum)
     *     dp[i] = "can some of the elements seen so far sum to i?"
     *     target = sum of the nums in the array / 2: one subset reaching it
     *              leaves the rest summing to it too
     *
     *     after num: dp[j] is true if dp[j] already was, or dp[j - num] was
     *         base case: dp[0] = true
     * translated from go/dsa/dp/knapsack.go
     */
    pub fn can_partition(nums: Vec<i32>) -> bool {
        let total: i32 = nums.iter().sum();
        if total % 2 != 0 {
            return false; // an odd total can't split into equal halves
        }
        let target = (total / 2) as usize;
        let mut dp = vec![false; target + 1];
        dp[0] = true;
        for &num in &nums {
            // downward, so each number is used at most once: dp[j - num] is
            // still the value from before this number
            for j in (num as usize..=target).rev() {
                dp[j] = dp[j] || dp[j - num as usize];
            }
        }
        dp[target]
    }

    // can_partition_memoization: the same subset sum top-down. valid(t, i)
    // asks whether some of nums[i..] sum to t, by skipping or taking nums[i],
    // with each (t, i) cached. It nests at most nums.len() = 200 calls deep.
    // Time: O(n × sum)
    // Space: O(n × sum) for the cache
    pub fn can_partition_memoization(nums: Vec<i32>) -> bool {
        fn valid(t: i32, i: usize, nums: &[i32], memo: &mut HashMap<(i32, usize), bool>) -> bool {
            if t == 0 {
                return true;
            }
            if i == nums.len() || t < 0 {
                return false;
            }
            if let Some(&known) = memo.get(&(t, i)) {
                return known;
            }
            let found = valid(t, i + 1, nums, memo) || valid(t - nums[i], i + 1, nums, memo);
            memo.insert((t, i), found);
            found
        }

        let total: i32 = nums.iter().sum();
        total % 2 == 0 && valid(total / 2, 0, &nums, &mut HashMap::new())
    }

    /**
     * 494. Target Sum
     *
     * Given an array of integers nums and an integer target,
     * return the number of ways to assign + and - signs to make the sum equal to target.
     *
     *     ways[sum + total] stores num of ways the numbers so far sum to sum
     *
     * Sums run from -total to total, so they are stored at sum + total. Each
     * number reads only the row before it, so two rows replace Go's table.
     *
     * Time: O(n × total)
     * Space: O(total)
     * translated from go/dsa/dp/knapsack.go
     */
    pub fn find_target_sum_ways(nums: Vec<i32>, target: i32) -> i32 {
        let total: i32 = nums.iter().sum();
        if target.abs() > total {
            return 0; // out of reach
        }
        let offset = total as usize;
        let mut ways = vec![0; 2 * offset + 1];
        ways[offset] = 1; // 0 sum before starting
        for &num in &nums {
            let num = num as usize;
            let mut after = vec![0; 2 * offset + 1];
            for (at, &count) in ways.iter().enumerate().filter(|&(_, &count)| count > 0) {
                after[at + num] += count; // add num; stays inside, since |sum| <= total
                after[at - num] += count; // subtract it; num = 0 counts twice: +0 and -0 differ
            }
            ways = after;
        }
        ways[(target + total) as usize]
    }

    // find_target_sum_ways_memoization: the same count top-down, adding or
    // subtracting each number in turn, with each (index, sum) cached. It nests
    // at most nums.len() = 20 calls deep.
    // Time: O(n × total)
    // Space: O(n × total) for the cache
    pub fn find_target_sum_ways_memoization(nums: Vec<i32>, target: i32) -> i32 {
        fn count(
            idx: usize,
            sum: i32,
            nums: &[i32],
            target: i32,
            memo: &mut HashMap<(usize, i32), i32>,
        ) -> i32 {
            if idx == nums.len() {
                return i32::from(sum == target);
            }
            if let Some(&known) = memo.get(&(idx, sum)) {
                return known;
            }
            let ways = count(idx + 1, sum + nums[idx], nums, target, memo)
                + count(idx + 1, sum - nums[idx], nums, target, memo);
            memo.insert((idx, sum), ways);
            ways
        }

        count(0, 0, &nums, target, &mut HashMap::new())
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/knapsack_test.go, run on every version,
 * plus brute-force checks and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Partition = fn(Vec<i32>) -> bool;
    type TargetSum = fn(Vec<i32>, i32) -> i32;
    const PARTITION: [(&str, Partition); 2] = [
        ("tabulation", Solution::can_partition),
        ("memoization", Solution::can_partition_memoization),
    ];
    const TARGET_SUM: [(&str, TargetSum); 2] = [
        ("tabulation", Solution::find_target_sum_ways),
        ("memoization", Solution::find_target_sum_ways_memoization),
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
    fn max_sub_array() {
        // same cases as Test_maxSubArray in go/dsa/dp/knapsack_test.go
        let cases: [(&[i32], i32); 8] = [
            (&[-2, 1, -3, 4, -1, 2, 1, -5, 4], 6),
            (&[1], 1),
            (&[5, 4, -1, 7, 8], 23),
            (&[-3, -1, -2], -1),
            (&[-5], -5),
            (&[-1, 2], 2),
            (&[3, 3, 3], 9),
            (&[2, -1, 2, -1, 3], 5),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::max_sub_array(nums.to_vec()), want, "{nums:?}");
            assert_eq!(
                Solution::max_sub_array_alt(nums.to_vec()),
                want,
                "alt: {nums:?}"
            );
        }
    }

    #[test]
    fn max_product() {
        // same cases as Test_maxProduct in go/dsa/dp/knapsack_test.go
        let cases: [(&[i32], i32); 9] = [
            (&[2, 3, -2, 4], 6),
            (&[-2, 0, -1], 0),
            (&[5], 5),
            (&[-3], -3),
            (&[1, 2, 3, 4], 24),
            (&[-2, -3], 6),
            (&[3, -1, 4, 0, 2], 4),
            (&[-1, -2, -3, -4], 24),
            (&[-1, -2, -3], 6),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::max_product(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn subarrays_match_brute_force() {
        let mut next = lcg(53);
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(10)).map(|_| next(11) as i32 - 5).collect();
            let (mut best_sum, mut best_product) = (i32::MIN, i32::MIN);
            for i in 0..nums.len() {
                for j in i + 1..=nums.len() {
                    best_sum = best_sum.max(nums[i..j].iter().sum());
                    best_product = best_product.max(nums[i..j].iter().product());
                }
            }
            assert_eq!(Solution::max_sub_array(nums.clone()), best_sum, "{nums:?}");
            assert_eq!(
                Solution::max_sub_array_alt(nums.clone()),
                best_sum,
                "{nums:?}"
            );
            assert_eq!(
                Solution::max_product(nums.clone()),
                best_product,
                "{nums:?}"
            );
        }
    }

    #[test]
    fn can_partition() {
        // same cases as Test_canPartition in go/dsa/dp/knapsack_test.go
        let cases: [(&[i32], bool); 10] = [
            (&[1, 5, 11, 5], true),
            (&[1, 2, 3, 5], false),
            (&[1, 2, 5], false),
            (&[4, 4], true),
            (&[1, 3], false),
            (&[1, 2, 3, 4, 5], false),
            (&[2, 2, 2, 2], true),
            (&[3, 3, 3, 4, 5], true),
            (&[1, 10], false),
            (&[3, 3, 3, 3, 4], false), // the memoized version revisits a cached (target, index)
        ];
        for (name, partition) in PARTITION {
            for (nums, want) in cases {
                assert_eq!(partition(nums.to_vec()), want, "{name}: {nums:?}");
            }
        }
    }

    #[test]
    fn can_partition_versions_agree() {
        let mut next = lcg(416);
        for _ in 0..300 {
            let nums: Vec<i32> = (0..1 + next(12)).map(|_| 1 + next(10) as i32).collect();
            assert_eq!(
                Solution::can_partition(nums.clone()),
                Solution::can_partition_memoization(nums.clone()),
                "{nums:?}"
            );
        }
    }

    #[test]
    fn can_partition_largest_inputs() {
        // LeetCode's limits: 200 numbers up to 100
        let pairs: Vec<i32> = (0..200).map(|i| 2 * (1 + i % 50)).collect(); // four copies of 2..100
        // 199 × 98 + 100 = 19,602: half is odd, and every number is even
        let unsplittable: Vec<i32> = std::iter::once(100)
            .chain(std::iter::repeat_n(98, 199))
            .collect();
        for (name, partition) in PARTITION {
            assert!(partition(pairs.clone()), "{name}");
            assert!(!partition(unsplittable.clone()), "{name}");
        }
    }

    #[test]
    fn find_target_sum_ways() {
        // same cases as Test_findTargetSumWays in go/dsa/dp/knapsack_test.go
        let cases: [(&[i32], i32, i32); 9] = [
            (&[1, 1, 1, 1, 1], 3, 5),
            (&[1], 1, 1),
            (&[1], -1, 1),
            (&[1], 2, 0),
            (&[1, 1], 0, 2),
            (&[2, 3], 5, 1),
            (&[2, 3], -5, 1),
            (&[1, 2, 1], 2, 2),
            (&[0, 0, 1], 1, 4), // +0 and -0 count separately: 2 × 2 × 1
        ];
        for (name, target_sum) in TARGET_SUM {
            for (nums, target, want) in cases {
                assert_eq!(
                    target_sum(nums.to_vec(), target),
                    want,
                    "{name}: {nums:?} {target}"
                );
            }
        }
    }

    #[test]
    fn find_target_sum_ways_matches_every_sign() {
        let mut next = lcg(494);
        for _ in 0..200 {
            let nums: Vec<i32> = (0..1 + next(10)).map(|_| next(7) as i32).collect();
            let target = next(21) as i32 - 10;
            let want = (0u32..1 << nums.len())
                .filter(|signs| {
                    let sum: i32 = nums
                        .iter()
                        .enumerate()
                        .map(|(i, &v)| if signs >> i & 1 == 1 { v } else { -v })
                        .sum();
                    sum == target
                })
                .count() as i32;
            for (name, target_sum) in TARGET_SUM {
                assert_eq!(
                    target_sum(nums.clone(), target),
                    want,
                    "{name}: {nums:?} {target}"
                );
            }
        }
    }

    #[test]
    fn find_target_sum_ways_largest_input() {
        // LeetCode's limits: 20 numbers summing to at most 1000
        let nums = vec![
            0, 0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 0, 1, 1, 2, 3, 5,
        ];
        let want = Solution::find_target_sum_ways(nums.clone(), 0);
        assert!(want > 0);
        assert_eq!(Solution::find_target_sum_ways_memoization(nums, 0), want);
    }
}
