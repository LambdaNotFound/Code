//! LeetCode DP problems: coin change I and II

pub struct Solution;

impl Solution {
    /**
     * 322. Coin Change
     *
     * Return the fewest number of coins that you need to make up that amount.
     * If that amount of money cannot be made up by any combination of the coins, return -1.
     *
     * You may assume that you have an infinite number of each kind of coin.
     *
     * DynamicProgramming
     *     dp[i] stores the minimum number of coins used for amount i:
     *
     *     dp[i] = min(dp[i - coin] + 1) over the coins that fit
     *         base case: dp[0] = 0
     *
     * None marks an amount no coins make, where Go uses math.MaxInt, so the
     * min skips it with filter_map and nothing can overflow.
     *
     * Time: O(amount × len(coins))
     * Space: O(amount)
     * translated from go/dsa/dp/coin_change.go
     */
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let mut dp: Vec<Option<i32>> = vec![None; amount + 1];
        dp[0] = Some(0);
        for a in 1..=amount {
            dp[a] = coins
                .iter()
                .map(|&coin| coin as usize)
                .filter(|&coin| coin <= a)
                .filter_map(|coin| dp[a - coin])
                .min()
                .map(|fewest| fewest + 1);
        }
        dp[amount].unwrap_or(-1)
    }

    // coin_change_naive: plain recursion, trying every coin as the next one. It
    // solves the same remainders again and again, so it is exponential; it is
    // here for comparison, and LeetCode's limits time it out.
    // Time: O(len(coins)^(amount / smallest coin))
    // Space: O(amount / smallest coin) for the recursion
    pub fn coin_change_naive(coins: Vec<i32>, amount: i32) -> i32 {
        fn fewest(coins: &[i32], remain: i32) -> Option<i32> {
            if remain == 0 {
                return Some(0);
            }
            coins
                .iter()
                .filter(|&&coin| coin <= remain)
                .filter_map(|&coin| fewest(coins, remain - coin))
                .min()
                .map(|f| f + 1)
        }
        fewest(&coins, amount).unwrap_or(-1)
    }

    // coin_change_recursion_memoization: the naive recursion with each
    // remainder's answer cached. The cache holds Option<Option<i32>>: None for
    // not solved yet, Some(None) for no coins make it. Each coin taken nests
    // one call deeper: measured in a debug build on a test thread's 2 MiB
    // stack, a coin of 1 reaches amount 9,000 and overflows the stack at
    // LeetCode's largest, 10⁴. The tables have no such limit.
    // Time: O(amount × len(coins))
    // Space: O(amount) for the cache and the recursion
    pub fn coin_change_recursion_memoization(coins: Vec<i32>, amount: i32) -> i32 {
        fn fewest(coins: &[i32], remain: usize, memo: &mut [Option<Option<i32>>]) -> Option<i32> {
            if remain == 0 {
                return Some(0);
            }
            if let Some(known) = memo[remain] {
                return known;
            }
            let mut best: Option<i32> = None;
            for &coin in coins {
                let coin = coin as usize;
                if coin <= remain
                    && let Some(rest) = fewest(coins, remain - coin, memo)
                {
                    best = Some(best.map_or(rest + 1, |b| b.min(rest + 1)));
                }
            }
            memo[remain] = Some(best);
            best
        }

        let mut memo = vec![None; amount as usize + 1];
        fewest(&coins, amount as usize, &mut memo).unwrap_or(-1)
    }

    // coin_change_2d_dp: the unbounded-knapsack table. dp[c][a] is the fewest
    // coins for amount a using only the first c coins: skip coin c, or use it
    // once more and stay on row c.
    // Time: O(amount × len(coins))
    // Space: O(amount × len(coins))
    pub fn coin_change_2d_dp(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let mut dp = vec![vec![None; amount + 1]; coins.len() + 1];
        for row in &mut dp {
            row[0] = Some(0);
        }
        for c in 1..=coins.len() {
            let coin = coins[c - 1] as usize;
            for a in 1..=amount {
                let use_again = if a >= coin {
                    dp[c][a - coin].map(|f: i32| f + 1)
                } else {
                    None
                };
                dp[c][a] = match (dp[c - 1][a], use_again) {
                    (Some(skip), Some(take)) => Some(skip.min(take)),
                    (skip, take) => skip.or(take),
                };
            }
        }
        dp[coins.len()][amount].unwrap_or(-1)
    }

    // coin_change_1d_dp: the 2-D table folded onto one row, coins in the outer
    // loop. Amounts rise within a coin's pass, so dp[a - coin] may already use
    // that coin: coins are unlimited.
    // Time: O(amount × len(coins))
    // Space: O(amount)
    pub fn coin_change_1d_dp(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let mut dp: Vec<Option<i32>> = vec![None; amount + 1];
        dp[0] = Some(0);
        for &coin in &coins {
            for a in coin as usize..=amount {
                if let Some(rest) = dp[a - coin as usize] {
                    dp[a] = Some(dp[a].map_or(rest + 1, |f| f.min(rest + 1)));
                }
            }
        }
        dp[amount].unwrap_or(-1)
    }

    /**
     * 518. Coin Change II => 39. Combination Sum
     *
     * Return the number of combinations that make up that amount.
     * If that amount of money cannot be made up by any combination of the coins, return 0.
     *
     * Coins go in the outer loop, so each combination is counted once, in coin
     * order; with amounts outside, as in 377, every ordering would count.
     * LeetCode promises the answer fits in 32 bits, not the counts for smaller
     * amounts, which panic in a debug build if they overflow. The table only
     * adds, so wrapping_add keeps it exact modulo 2³², and the answer comes out
     * exact.
     *
     * Time: O(amount × len(coins))
     * Space: O(amount)
     * translated from go/dsa/dp/coin_change.go
     */
    pub fn change(amount: i32, coins: Vec<i32>) -> i32 {
        let amount = amount as usize;
        let mut dp = vec![0i32; amount + 1];
        dp[0] = 1;
        for &coin in &coins {
            // coins outer → each coin considered in fixed order
            for a in coin as usize..=amount {
                dp[a] = dp[a].wrapping_add(dp[a - coin as usize]);
            }
        }
        dp[amount]
    }

    // change_naive: plain recursion. At each coin, either use it once more and
    // stay on it, or move past it for good. Exponential, for comparison only.
    // Time: O(2^(amount / smallest coin + len(coins)))
    // Space: O(amount / smallest coin + len(coins)) for the recursion
    pub fn change_naive(amount: i32, coins: Vec<i32>) -> i32 {
        fn ways(remain: i32, coins: &[i32]) -> i32 {
            match coins.first() {
                _ if remain == 0 => 1,
                Some(&coin) if remain > 0 => ways(remain - coin, coins) + ways(remain, &coins[1..]),
                _ => 0,
            }
        }
        ways(amount, &coins)
    }

    // change_recursion_memoization: the naive recursion with each (coin,
    // amount) pair's count cached. Every state it visits counts toward the
    // answer, so plain addition is safe. Each coin used or skipped nests one
    // call deeper; measured in a debug build, amount 5,000 with a coin of 1,
    // LeetCode's deepest case, fits a test thread's 2 MiB stack.
    // Time: O(amount × len(coins))
    // Space: O(amount × len(coins)) for the cache
    pub fn change_recursion_memoization(amount: i32, coins: Vec<i32>) -> i32 {
        fn ways(remain: usize, pos: usize, coins: &[i32], memo: &mut [Vec<Option<i32>>]) -> i32 {
            if remain == 0 {
                return 1;
            }
            if pos == coins.len() {
                return 0;
            }
            if let Some(count) = memo[pos][remain] {
                return count;
            }
            let coin = coins[pos] as usize;
            let mut count = ways(remain, pos + 1, coins, memo);
            if coin <= remain {
                count += ways(remain - coin, pos, coins, memo);
            }
            memo[pos][remain] = Some(count);
            count
        }

        let mut memo = vec![vec![None; amount as usize + 1]; coins.len()];
        ways(amount as usize, 0, &coins, &mut memo)
    }

    // change_2d_dp: the table behind change. dp[c][a] counts the ways to make a
    // from the first c coins: those that skip coin c, plus those that use it
    // again. It adds with wrapping_add, as change does.
    // Time: O(amount × len(coins))
    // Space: O(amount × len(coins))
    pub fn change_2d_dp(amount: i32, coins: Vec<i32>) -> i32 {
        let amount = amount as usize;
        let mut dp = vec![vec![0i32; amount + 1]; coins.len() + 1];
        for row in &mut dp {
            row[0] = 1;
        }
        for c in 1..=coins.len() {
            let coin = coins[c - 1] as usize;
            for a in 1..=amount {
                let use_again = if a >= coin { dp[c][a - coin] } else { 0 };
                dp[c][a] = dp[c - 1][a].wrapping_add(use_again);
            }
        }
        dp[coins.len()][amount]
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/coin_change_test.go, run on every version,
 * plus checks that the versions agree and LeetCode's largest amounts.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Solve = fn(Vec<i32>, i32) -> i32;
    type Count = fn(i32, Vec<i32>) -> i32;

    const FEWEST: [(&str, Solve); 5] = [
        ("tabulation", Solution::coin_change),
        ("1d", Solution::coin_change_1d_dp),
        ("2d", Solution::coin_change_2d_dp),
        ("memoization", Solution::coin_change_recursion_memoization),
        ("naive", Solution::coin_change_naive),
    ];
    const WAYS: [(&str, Count); 4] = [
        ("tabulation", Solution::change),
        ("2d", Solution::change_2d_dp),
        ("memoization", Solution::change_recursion_memoization),
        ("naive", Solution::change_naive),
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

    /// k distinct values from lo..lo + span.
    fn distinct(next: &mut impl FnMut(u64) -> u64, k: u64, lo: i32, span: u64) -> Vec<i32> {
        let mut values: Vec<i32> = (0..k).map(|_| lo + next(span) as i32).collect();
        values.sort_unstable();
        values.dedup();
        values
    }

    #[test]
    fn coin_change() {
        // same cases as Test_coinChange in go/dsa/dp/coin_change_test.go
        let cases: [(&[i32], i32, i32); 8] = [
            (&[1, 2, 5], 11, 3),
            (&[2], 3, -1),
            (&[1], 0, 0),
            (&[5], 5, 1),
            (&[1, 3, 4], 6, 2),
            (&[10], 3, -1),
            (&[2], 10, 5),
            (&[1, 5, 6, 9], 11, 2), // 5 + 6; greedy would take 9 + 1 + 1
        ];
        for (name, fewest) in FEWEST {
            for (coins, amount, want) in cases {
                assert_eq!(
                    fewest(coins.to_vec(), amount),
                    want,
                    "{name}: {coins:?} {amount}"
                );
            }
        }
    }

    #[test]
    fn coin_change_versions_agree() {
        let mut next = lcg(322);
        for _ in 0..200 {
            let k = 1 + next(3);
            let coins = distinct(&mut next, k, 2, 10); // no 1, so some amounts fail
            let amount = next(25) as i32; // small enough for the naive version
            let want = Solution::coin_change_naive(coins.clone(), amount);
            for (name, fewest) in FEWEST {
                assert_eq!(
                    fewest(coins.clone(), amount),
                    want,
                    "{name}: {coins:?} {amount}"
                );
            }
        }
    }

    #[test]
    fn coin_change_largest_amount() {
        // LeetCode's largest amount, 10⁴, with 12 coins
        let coins = vec![186, 419, 83, 408, 7, 13, 29, 31, 37, 41, 43, 47];
        let want = Solution::coin_change(coins.clone(), 10_000);
        assert!(want > 0);
        for (name, fewest) in &FEWEST[..4] {
            assert_eq!(fewest(coins.clone(), 10_000), want, "{name}");
        }
    }

    #[test]
    fn change() {
        // same cases as Test_change in go/dsa/dp/coin_change_test.go
        let cases: [(i32, &[i32], i32); 7] = [
            (5, &[1, 2, 5], 4),
            (3, &[2], 0),
            (10, &[10], 1),
            (0, &[1, 2, 3], 1),
            (4, &[2], 1),
            (4, &[1, 2, 3], 4),
            (5, &[2, 4], 0),
        ];
        for (name, ways) in WAYS {
            for (amount, coins, want) in cases {
                assert_eq!(
                    ways(amount, coins.to_vec()),
                    want,
                    "{name}: {amount} {coins:?}"
                );
            }
        }
    }

    #[test]
    fn change_versions_agree() {
        let mut next = lcg(518);
        for _ in 0..200 {
            let k = 1 + next(4);
            let coins = distinct(&mut next, k, 1, 10);
            let amount = next(25) as i32;
            let want = Solution::change_naive(amount, coins.clone());
            for (name, ways) in WAYS {
                assert_eq!(
                    ways(amount, coins.clone()),
                    want,
                    "{name}: {amount} {coins:?}"
                );
            }
        }
    }

    #[test]
    fn change_largest_amount() {
        // LeetCode's largest amount, 5000, with 29 coins from 300 to 1000; the
        // count, 3,064,435, fits in 32 bits as LeetCode promises (computed with
        // Python's unbounded ints)
        let coins: Vec<i32> = (300..=1000).step_by(25).collect();
        for (name, ways) in &WAYS[..3] {
            assert_eq!(ways(5000, coins.clone()), 3_064_435, "{name}");
        }
    }

    #[test]
    fn change_survives_overflowing_entries() {
        // coins 1 to 12 make 300 in more ways than i32 holds. LeetCode never
        // asks that, but the smaller amounts on the way to a fitting answer
        // can be this large: the tables must not panic, and must match i64
        // counts modulo 2³²
        let coins: Vec<i32> = (1..=12).collect();
        let mut wide = vec![0i64; 301];
        wide[0] = 1;
        for &coin in &coins {
            for a in coin as usize..=300 {
                wide[a] = wide[a].wrapping_add(wide[a - coin as usize]);
            }
        }
        assert!(
            wide[300] > i64::from(i32::MAX),
            "the count must overflow i32 for this test to mean anything"
        );
        assert_eq!(Solution::change(300, coins.clone()), wide[300] as i32);
        assert_eq!(Solution::change_2d_dp(300, coins), wide[300] as i32);
    }

    #[test]
    fn memoization_depth() {
        // half the depths measured to fit (9,000 for 322 with a coin of 1),
        // since frame sizes vary by platform; 518 fits at LeetCode's 5,000
        assert_eq!(
            Solution::coin_change_recursion_memoization(vec![1], 4_500),
            4_500
        );
        assert_eq!(Solution::change_recursion_memoization(2_500, vec![1]), 1);
    }
}
