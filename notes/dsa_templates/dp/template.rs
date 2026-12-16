//! Dynamic programming deep dive: the method on one problem, solved every
//! way: plain recursion, top-down memoization, a bottom-up table, constant
//! space, and reconstructing the choices (House Robber, 198). Each
//! submodule holds one family of state shapes:
//!
//! | module | state | problems |
//! |---|---|---|
//! | `linear` | dp\[i\] over a prefix | 91, 53, 152, 139 |
//! | `knapsack` | dp\[capacity\] over items | 0/1, unbounded, counting |
//! | `sequences` | dp\[i\]\[j\] over two prefixes | 1143, 72, 44, 300 |
//! | `grid` | dp\[r\]\[c\] over cells | 63, 64, 221 |
//! | `interval` | dp\[i\]\[j\] over a substring | 647, 516, 312 |
//! | `state_machine` | a few states per step | 309, 714, 188 |
//! | `tree` | a tuple per subtree | 337 |
//! | `digit` | (position, tight, state) | 233 |
//!
//! Rust closures can't call themselves, so recursive DP is a nested `fn`
//! that takes the memo as `&mut`. Lines marked SLOT change from problem to
//! problem.

#[path = "digit.rs"]
pub mod digit;
#[path = "grid.rs"]
pub mod grid;
#[path = "interval.rs"]
pub mod interval;
#[path = "knapsack.rs"]
pub mod knapsack;
#[path = "linear.rs"]
pub mod linear;
#[path = "sequences.rs"]
pub mod sequences;
#[path = "state_machine.rs"]
pub mod state_machine;
#[path = "tree.rs"]
pub mod tree;

/// `best(i)` = most money from the first i houses; exponential without a memo.
pub fn rob_naive(nums: &[i32]) -> i32 {
    fn best(nums: &[i32], i: usize) -> i32 {
        match i {
            0 => 0,
            1 => nums[0],
            _ => best(nums, i - 1).max(best(nums, i - 2) + nums[i - 1]),
        }
    }
    best(nums, nums.len())
}

/// Top-down: the same recursion, each state computed once. O(n). 198.
pub fn rob_memo(nums: &[i32]) -> i32 {
    fn best(nums: &[i32], i: usize, memo: &mut [Option<i32>]) -> i32 {
        if i < 2 {
            return if i == 0 { 0 } else { nums[0] };
        }
        if let Some(v) = memo[i] {
            return v;
        }
        let v = best(nums, i - 1, memo).max(best(nums, i - 2, memo) + nums[i - 1]); // SLOT: the transition
        memo[i] = Some(v);
        v
    }
    best(nums, nums.len(), &mut vec![None; nums.len() + 1])
}

fn rob_dp(nums: &[i32]) -> Vec<i32> {
    let mut dp = vec![0; nums.len() + 1];
    dp[1] = nums[0];
    for i in 2..=nums.len() {
        dp[i] = dp[i - 1].max(dp[i - 2] + nums[i - 1]);
    }
    dp
}

/// Bottom-up: dp\[i\] filled in increasing i. O(n) time and space, no recursion.
pub fn rob_table(nums: &[i32]) -> i32 {
    rob_dp(nums)[nums.len()]
}

/// Only the last two states: O(1) space. 198, 213, 740, 2560.
pub fn rob(nums: &[i32]) -> i32 {
    let (mut prev2, mut prev1) = (0, 0); // best(i-2), best(i-1)
    for &v in nums {
        (prev2, prev1) = (prev1, prev1.max(prev2 + v));
    }
    prev1
}

/// Indices of a best set of houses, walking the table back from the answer.
pub fn rob_houses(nums: &[i32]) -> Vec<usize> {
    let dp = rob_dp(nums);
    let mut houses = Vec::new();
    let mut i = nums.len();
    while i > 0 {
        if dp[i] == dp[i - 1] {
            i -= 1; // skipping house i-1 was optimal
        } else {
            houses.push(i - 1);
            i = i.saturating_sub(2);
        }
    }
    houses.reverse();
    houses
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(rob_houses(&[2, 7, 9, 3, 1]), [0, 2, 4]);
        assert_eq!(rob_houses(&[1, 2, 3, 1]), [0, 2]);
        assert_eq!(rob_houses(&[2, 1, 1, 2]), [0, 3]);
    }

    /// All versions agree on every array of length 1..=7 with values 0..4.
    #[test]
    fn versions_agree() {
        for len in 1..=7u32 {
            for code in 0..4usize.pow(len) {
                let nums: Vec<i32> = (0..len)
                    .map(|k| ((code / 4usize.pow(k)) % 4) as i32)
                    .collect();
                let want = rob_naive(&nums);
                assert_eq!(
                    [rob_memo(&nums), rob_table(&nums), rob(&nums)],
                    [want; 3],
                    "{nums:?}"
                );
                let houses = rob_houses(&nums);
                assert!(houses.windows(2).all(|w| w[1] - w[0] >= 2), "{nums:?}");
                assert_eq!(
                    houses.iter().map(|&h| nums[h]).sum::<i32>(),
                    want,
                    "{nums:?}"
                );
            }
        }
    }
}
