//! LeetCode DP problems: best time to buy and sell stock

pub struct Solution;

impl Solution {
    /**
     * 121. Best Time to Buy and Sell Stock
     *
     * Buy on one day and sell on a later one; return the most profit, or 0.
     *
     * Track the lowest price so far: selling today earns today's price minus
     * it. One fold carries both through the prices.
     *
     * Time: O(n)
     * Space: O(1)
     * translated from go/dsa/dp/max_profit.go
     */
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let (_, profit) = prices
            .iter()
            .fold((prices[0], 0), |(lowest, profit), &price| {
                (lowest.min(price), profit.max(price - lowest))
            });
        profit
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/max_profit_test.go, a check against every
 * pair of days, and LeetCode's longest list.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_profit() {
        // same cases as Test_maxProfit in go/dsa/dp/max_profit_test.go
        let cases: [(&[i32], i32); 9] = [
            (&[7, 1, 5, 3, 6, 4], 5),
            (&[7, 6, 4, 3, 1], 0),
            (&[5], 0),
            (&[1, 10], 9),
            (&[10, 1], 0),
            (&[1, 2, 3, 4, 5], 4),
            (&[5, 4, 3, 2, 10], 8),
            (&[3, 3, 3, 3], 0),
            (&[3, 1, 4, 1, 5, 9, 2, 6], 8),
        ];
        for (prices, want) in cases {
            assert_eq!(Solution::max_profit(prices.to_vec()), want, "{prices:?}");
        }
    }

    #[test]
    fn max_profit_matches_every_pair() {
        let mut state: u64 = 121;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let prices: Vec<i32> = (0..1 + next(15)).map(|_| next(21) as i32).collect();
            let mut want = 0;
            for i in 0..prices.len() {
                for j in i + 1..prices.len() {
                    want = want.max(prices[j] - prices[i]);
                }
            }
            assert_eq!(Solution::max_profit(prices.clone()), want, "{prices:?}");
        }
    }

    #[test]
    fn max_profit_largest_input() {
        // LeetCode's longest list, 10⁵ prices: falling, then one late rise
        let mut prices: Vec<i32> = (1..=100_000).rev().collect();
        prices.push(100_001);
        assert_eq!(Solution::max_profit(prices), 100_000);
    }
}
