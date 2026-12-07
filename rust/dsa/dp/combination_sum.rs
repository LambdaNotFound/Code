//! LeetCode DP problems: combination sum I and IV

pub struct Solution;

impl Solution {
    /**
     * 39. Combination Sum
     *
     * Given an array of distinct integers candidates and a target integer target,
     * return a list of all unique combinations of candidates where the chosen numbers sum to target.
     *
     * dp[amount] holds every combination that sums to amount. Candidates go in
     * the outer loop, so each combination is built in candidate order and no two
     * orderings of the same numbers are both counted. The new combinations are
     * collected before they are added, since dp[amount - candidate] is borrowed
     * while they are built.
     *
     * Time: O(candidates × target × C × L) and Space: O(target × C × L), where C
     * is the most combinations one amount has and L the longest combination
     * translated from go/dsa/dp/combination_sum.go
     */
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let target = target as usize;
        let mut dp: Vec<Vec<Vec<i32>>> = vec![Vec::new(); target + 1];
        dp[0].push(Vec::new()); // one way to sum to 0: the empty combination
        for &candidate in &candidates {
            let c = candidate as usize;
            for amount in c..=target {
                // rising amounts: a candidate can repeat
                let extended: Vec<Vec<i32>> = dp[amount - c]
                    .iter()
                    .map(|combo| [combo.as_slice(), &[candidate]].concat())
                    .collect();
                dp[amount].extend(extended);
            }
        }
        std::mem::take(&mut dp[target])
    }

    /**
     * 377. Combination Sum IV <- permutations
     *
     * Given an array of distinct integers nums and a target integer target,
     * return the number of possible combinations that add up to target.
     * Different orders count as different combinations.
     *
     * dp[amount] = sum of dp[amount - num] over the nums that fit
     *
     * Amounts go in the outer loop, so every number can come last in a sequence
     * summing to amount: that counts orderings. LeetCode promises the answer
     * fits in 32 bits, but amounts that never feed into target can overflow,
     * which panics in a debug build. The table only adds, so wrapping_add keeps
     * every entry exact modulo 2³², and the answer, which fits, comes out exact.
     *
     * Time: O(target × len(nums))
     * Space: O(target)
     * translated from go/dsa/dp/combination_sum.go
     */
    pub fn combination_sum4(nums: Vec<i32>, target: i32) -> i32 {
        let target = target as usize;
        let mut dp = vec![0i32; target + 1];
        dp[0] = 1; // one way to sum to 0: pick nothing
        for amount in 1..=target {
            for &num in &nums {
                let num = num as usize;
                if num <= amount {
                    dp[amount] = dp[amount].wrapping_add(dp[amount - num]);
                }
            }
        }
        dp[target]
    }

    // combination_sum4_memoization: the same count top-down, cached per
    // remaining amount. It only visits amounts reachable from target, each of
    // which counts toward the answer, so none can pass it and plain addition
    // is safe. Each number taken nests one call deeper; target 1,000 with
    // nums = [1], LeetCode's deepest case, fits a test thread's 2 MiB stack.
    // Time: O(target × len(nums))
    // Space: O(target) for the cache and the recursion
    pub fn combination_sum4_memoization(nums: Vec<i32>, target: i32) -> i32 {
        fn dfs(remaining: usize, nums: &[i32], memo: &mut [Option<i32>]) -> i32 {
            if remaining == 0 {
                return 1;
            }
            if let Some(count) = memo[remaining] {
                return count;
            }
            let mut count = 0;
            for &num in nums {
                if num as usize <= remaining {
                    count += dfs(remaining - num as usize, nums, memo);
                }
            }
            memo[remaining] = Some(count);
            count
        }

        let mut memo = vec![None; target as usize + 1];
        dfs(target as usize, &nums, &mut memo)
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/combination_sum_test.go, run on both 377
 * versions, plus a check that they agree and a table that overflows.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combination_sum() {
        // same cases as Test_combinationSum in go/dsa/dp/combination_sum_test.go
        type Case = (&'static [i32], i32, &'static [&'static [i32]]);
        let cases: [Case; 5] = [
            (&[2, 3, 6, 7], 7, &[&[2, 2, 3], &[7]]),
            (&[2, 3], 6, &[&[2, 2, 2], &[3, 3]]),
            (&[2], 3, &[]),
            (&[3], 9, &[&[3, 3, 3]]),
            (&[1, 2], 3, &[&[1, 1, 1], &[1, 2]]),
        ];
        for (candidates, target, want) in cases {
            let mut got = Solution::combination_sum(candidates.to_vec(), target);
            for combo in &mut got {
                combo.sort_unstable();
            }
            got.sort();
            let want: Vec<Vec<i32>> = want.iter().map(|combo| combo.to_vec()).collect();
            assert_eq!(got, want, "{candidates:?} {target}");
        }
    }

    type Count = fn(Vec<i32>, i32) -> i32;
    const SUM4: [(&str, Count); 2] = [
        ("tabulation", Solution::combination_sum4),
        ("memoization", Solution::combination_sum4_memoization),
    ];

    #[test]
    fn combination_sum4() {
        // same cases as Test_combinationSum4 in go/dsa/dp/combination_sum_test.go
        let cases: [(&[i32], i32, i32); 8] = [
            (&[1, 2, 3], 4, 7),
            (&[9], 3, 0),
            (&[1], 3, 1),
            (&[1, 2], 3, 3),
            (&[1, 2], 0, 1), // outside LeetCode's constraints, kept as the base case
            (&[3], 3, 1),
            (&[1, 2, 3], 3, 4),
            (&[3, 33, 333], 1000, 0), // LeetCode's largest target; 1000 isn't a multiple of 3
        ];
        for (name, count) in SUM4 {
            for (nums, target, want) in cases {
                assert_eq!(
                    count(nums.to_vec(), target),
                    want,
                    "{name}: {nums:?} {target}"
                );
            }
        }
    }

    #[test]
    fn combination_sum4_versions_agree() {
        let mut state: u64 = 377;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let mut nums: Vec<i32> = (0..1 + next(4)).map(|_| 1 + next(12) as i32).collect();
            nums.sort_unstable();
            nums.dedup(); // distinct, as LeetCode's are
            let target = 1 + next(30) as i32;
            assert_eq!(
                Solution::combination_sum4(nums.clone(), target),
                Solution::combination_sum4_memoization(nums.clone(), target),
                "{nums:?} {target}"
            );
        }
    }

    #[test]
    fn combination_sum4_survives_overflowing_entries() {
        // with [3, 33, 333], the multiples of 3 below 1000 count orderings of
        // parts 1, 11 and 111 thirds, far past i32; 1000 isn't a multiple of 3,
        // so the answer is 0, and the table must not panic on the way
        assert_eq!(Solution::combination_sum4(vec![3, 33, 333], 1000), 0);
    }
}
