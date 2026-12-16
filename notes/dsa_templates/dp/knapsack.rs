//! Knapsack DP: items with sizes filling a capacity; the state is
//! dp\[capacity\].
//!
//! | switch | loop |
//! |---|---|
//! | each item once (0/1) | capacity runs DOWN: dp\[c-w\] is from before this item |
//! | any number of times | capacity runs UP: dp\[c-w\] may already include it |
//! | count combinations | items outside, capacity inside |
//! | count orderings | capacity outside, items inside |

/// Best value within capacity, each item at most once.
pub fn knapsack_01(weights: &[usize], values: &[u64], capacity: usize) -> u64 {
    let mut dp = vec![0; capacity + 1];
    for (&w, &v) in weights.iter().zip(values) {
        for c in (w..=capacity).rev() {
            // down: each item once
            dp[c] = dp[c].max(dp[c - w] + v); // SLOT: the combine
        }
    }
    dp[capacity]
}

/// Can a subset reach total/2? 0/1 with OR. 416, 1049.
pub fn can_partition(nums: &[usize]) -> bool {
    let total: usize = nums.iter().sum();
    if total % 2 == 1 {
        // == 1, not is_multiple_of: that is a recent std addition older judges lack
        return false;
    }
    let target = total / 2;
    let mut dp = vec![false; target + 1];
    dp[0] = true;
    for &v in nums {
        for s in (v..=target).rev() {
            dp[s] = dp[s] || dp[s - v];
        }
    }
    dp[target]
}

/// Count +/- signings reaching target = subsets summing to (total+target)/2. 494.
pub fn find_target_sum_ways(nums: &[usize], target: i64) -> u64 {
    let total: usize = nums.iter().sum();
    let shifted = total as i64 + target;
    if target.abs() > total as i64 || shifted % 2 == 1 {
        return 0;
    }
    let p = (shifted / 2) as usize;
    let mut dp = vec![0u64; p + 1];
    dp[0] = 1;
    for &v in nums {
        for s in (v..=p).rev() {
            dp[s] += dp[s - v];
        }
    }
    dp[p]
}

/// Fewest coins, each reusable; `None` marks unreachable, so no sentinel
/// can overflow. 322, 279.
pub fn coin_change(coins: &[usize], amount: usize) -> Option<usize> {
    let mut dp: Vec<Option<usize>> = vec![None; amount + 1];
    dp[0] = Some(0);
    for a in 1..=amount {
        dp[a] = coins
            .iter()
            .filter(|&&c| c <= a)
            .filter_map(|&c| dp[a - c].map(|n| n + 1))
            .min();
    }
    dp[amount]
}

/// Multisets of coins summing to amount: coins outside. 518.
pub fn count_combinations(coins: &[usize], amount: usize) -> u64 {
    let mut dp = vec![0u64; amount + 1];
    dp[0] = 1;
    for &c in coins {
        for a in c..=amount {
            // up: coin c reusable
            dp[a] += dp[a - c];
        }
    }
    dp[amount]
}

/// Sequences summing to target, order matters: amounts outside. 377, 70.
pub fn count_orderings(nums: &[usize], target: usize) -> u64 {
    let mut dp = vec![0u64; target + 1];
    dp[0] = 1;
    for a in 1..=target {
        dp[a] = nums.iter().filter(|&&v| v <= a).map(|&v| dp[a - v]).sum();
    }
    dp[target]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_one() {
        assert_eq!(knapsack_01(&[1, 3, 4, 5], &[1, 4, 5, 7], 7), 9);
        assert_eq!(knapsack_01(&[5], &[10], 4), 0);
        assert!(can_partition(&[1, 5, 11, 5]));
        assert!(!can_partition(&[1, 2, 3, 5]));
        assert_eq!(find_target_sum_ways(&[1, 1, 1, 1, 1], 3), 5);
        assert_eq!(find_target_sum_ways(&[1], 2), 0);
        assert_eq!(find_target_sum_ways(&[0, 0, 1], 1), 4);
        assert_eq!(find_target_sum_ways(&[1, 2], -1), 1);
    }

    #[test]
    fn unbounded() {
        assert_eq!(coin_change(&[1, 2, 5], 11), Some(3));
        assert_eq!(coin_change(&[2], 3), None);
        assert_eq!(coin_change(&[1], 0), Some(0));
        assert_eq!(count_combinations(&[1, 2, 5], 5), 4);
        assert_eq!(count_combinations(&[2], 3), 0);
        assert_eq!(count_orderings(&[1, 2, 3], 4), 7);
    }
}
