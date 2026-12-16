//! Bottom-up dynamic programming, one template per state shape: linear,
//! unbounded knapsack (minimize and count), 0/1 knapsack, two sequences,
//! intervals, and longest increasing subsequence.
//!
//! Each fixes the state, the base case, the transition, and an iteration
//! order that computes every state before anything reads it. Top-down
//! memoization is in ../memoization. Lines marked SLOT change from problem
//! to problem.

/// Most money from non-adjacent houses. 198, 213, 70, 91, 746, 740.
/// `dp[i] = max(dp[i-1], dp[i-2] + nums[i])`; two variables replace the table.
pub fn rob(nums: &[i32]) -> i32 {
    let (mut prev2, mut prev1) = (0, 0); // dp[i-2], dp[i-1]
    for &v in nums {
        (prev2, prev1) = (prev1, prev1.max(prev2 + v)); // SLOT: the transition
    }
    prev1
}

/// Fewest coins summing to `amount`; coins reusable. `None` marks an
/// unreachable amount, so no sentinel can overflow. 322, 279.
pub fn coin_change(coins: &[usize], amount: usize) -> Option<usize> {
    let mut dp: Vec<Option<usize>> = vec![None; amount + 1];
    dp[0] = Some(0);
    for a in 1..=amount {
        dp[a] = coins
            .iter()
            .filter(|&&c| c <= a)
            .filter_map(|&c| dp[a - c].map(|n| n + 1)) // SLOT: the transition
            .min();
    }
    dp[amount]
}

/// Multisets of coins summing to `amount`. Coins outside: combinations;
/// amounts outside: orderings. 518, 377.
pub fn count_combinations(coins: &[usize], amount: usize) -> u64 {
    let mut dp = vec![0u64; amount + 1];
    dp[0] = 1;
    for &c in coins {
        // SLOT: coins outside → combinations, amounts outside → orderings
        for a in c..=amount {
            dp[a] += dp[a - c];
        }
    }
    dp[amount]
}

/// Two equal-sum halves? 0/1 knapsack with the capacity loop running
/// downward, so each item is used once. 416, 494.
pub fn can_partition(nums: &[usize]) -> bool {
    let total: usize = nums.iter().sum();
    if total % 2 == 1 {
        // == 1 rather than is_multiple_of, a recent std addition older judges lack
        return false;
    }
    let target = total / 2;
    let mut dp = vec![false; target + 1];
    dp[0] = true;
    for &v in nums {
        for s in (v..=target).rev() {
            // downward: each item once
            dp[s] = dp[s] || dp[s - v]; // SLOT: the transition
        }
    }
    dp[target]
}

/// LCS length; `dp[i][j]` covers `a[..i]` and `b[..j]`. 1143, 72, 583, 97, 44, 718.
pub fn longest_common_subsequence(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                // SLOT: the cell rule
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[a.len()][b.len()]
}

/// Palindromic substrings; interval DP with `i` running downward. 647, 5, 516.
pub fn count_substrings(s: &str) -> usize {
    let s = s.as_bytes();
    let n = s.len();
    let mut dp = vec![vec![false; n]; n];
    let mut count = 0;
    for i in (0..n).rev() {
        for j in i..n {
            dp[i][j] = s[i] == s[j] && (j - i < 2 || dp[i + 1][j - 1]); // SLOT: the interval rule
            count += usize::from(dp[i][j]);
        }
    }
    count
}

/// Longest strictly increasing subsequence, O(n log n). `tails[k]` is the
/// smallest tail of an increasing subsequence of length k + 1. 300, 354.
pub fn length_of_lis(nums: &[i32]) -> usize {
    let mut tails: Vec<i32> = Vec::new();
    for &v in nums {
        let i = tails.partition_point(|&t| t < v); // SLOT: t <= v for non-decreasing
        match tails.get_mut(i) {
            Some(t) => *t = v,
            None => tails.push(v),
        }
    }
    tails.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear() {
        assert_eq!(rob(&[2, 7, 9, 3, 1]), 12);
        assert_eq!(rob(&[]), 0);
    }

    #[test]
    fn knapsacks() {
        assert_eq!(coin_change(&[1, 2, 5], 11), Some(3));
        assert_eq!(coin_change(&[2], 3), None);
        assert_eq!(coin_change(&[1], 0), Some(0));
        assert_eq!(count_combinations(&[1, 2, 5], 5), 4);
        assert!(can_partition(&[1, 5, 11, 5]));
        assert!(!can_partition(&[1, 2, 3, 5]));
    }

    #[test]
    fn sequences_and_intervals() {
        assert_eq!(longest_common_subsequence("abcde", "ace"), 3);
        assert_eq!(longest_common_subsequence("abc", "def"), 0);
        assert_eq!((count_substrings("abc"), count_substrings("aaa")), (3, 6));
        assert_eq!(length_of_lis(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
        assert_eq!(length_of_lis(&[7, 7, 7]), 1);
    }
}
