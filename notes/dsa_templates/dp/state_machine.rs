//! State-machine DP: a few states per step, each fed by the states that can
//! move into it. Draw the diagram first; the code is one term per arrow, and
//! all states update from the previous step at once (tuple assignment).

/// `rest --buy--> hold --sell--> sold --wait--> rest`. 309, 122.
pub fn max_profit_cooldown(prices: &[i32]) -> i32 {
    let (mut hold, mut sold, mut rest) = (i32::MIN / 2, 0, 0);
    for &p in prices {
        (hold, sold, rest) = (hold.max(rest - p), hold + p, rest.max(sold)); // SLOT: one term per arrow
    }
    sold.max(rest)
}

/// Two states, cash and hold; the fee is paid on each sale. 714, 122.
pub fn max_profit_fee(prices: &[i32], fee: i32) -> i32 {
    let (mut cash, mut hold) = (0, -prices[0]);
    for &p in &prices[1..] {
        (cash, hold) = (cash.max(hold + p - fee), hold.max(cash - p));
    }
    cash
}

/// At most k transactions: buy\[j\] from sell\[j-1\], sell\[j\] from buy\[j\]. 188, 123, 121.
pub fn max_profit_k(k: usize, prices: &[i32]) -> i32 {
    let mut buy = vec![i32::MIN / 2; k + 1]; // can't hold a share before buying one
    let mut sell = vec![0; k + 1];
    for &p in prices {
        for j in 1..=k {
            buy[j] = buy[j].max(sell[j - 1] - p);
            sell[j] = sell[j].max(buy[j] + p);
        }
    }
    sell[k]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stocks() {
        assert_eq!(max_profit_cooldown(&[1, 2, 3, 0, 2]), 3);
        assert_eq!(max_profit_cooldown(&[1]), 0);
        assert_eq!(max_profit_fee(&[1, 3, 2, 8, 4, 9], 2), 8);
        assert_eq!(max_profit_fee(&[1, 3, 7, 5, 10, 3], 3), 6);
        assert_eq!(max_profit_k(2, &[2, 4, 1]), 2);
        assert_eq!(max_profit_k(2, &[3, 2, 6, 5, 0, 3]), 7);
        assert_eq!(max_profit_k(1, &[7, 6, 4, 3, 1]), 0);
    }
}
