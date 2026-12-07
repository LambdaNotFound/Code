//! Rod cutting; not a LeetCode problem

/**
 * Rod Cutting problem <= unbounded knapsack shape, 1-D Tabulation
 *
 * dp[i] is the best price for a rod of length i: the best over every length of
 * the first piece, its price plus the best for the rest.
 *
 * Time: O(length²)
 * Space: O(length)
 * translated from go/dsa/dp/rod_cutting.go (maxProfitRodCutting)
 */
pub fn max_profit_rod_cutting(length: usize, sale_price: &[i32]) -> i32 {
    let mut dp = vec![0; length + 1];
    for i in 1..=length {
        dp[i] = (1..=i)
            .map(|piece| dp[i - piece] + sale_price[piece - 1])
            .max()
            .unwrap_or(0);
    }
    dp[length]
}

/**
 * You are given a list of rod lengths, and you may cut any rod into smaller
 * pieces to produce rods of a single chosen integer length (sale_length). Each
 * cut costs cost_per_cut, and each resulting rod of length sale_length earns
 * revenue equal to sale_length × sale_price.
 *
 * pieces = L / sale_length, leftover = L % sale_length
 * cuts = pieces if leftover > 0 else pieces - 1
 * revenue = pieces * sale_length * sale_price
 * cost = cuts * cost_per_cut
 * rod_profit = revenue - cost, and a rod that would lose money is left uncut
 *
 * Time: O(max(rods) × len(rods))
 * Space: O(1)
 * translated from go/dsa/dp/rod_cutting.go (maxTotalProfit)
 */
pub fn max_total_profit(rods: &[i32], sale_price: f64, cost_per_cut: f64) -> f64 {
    let longest = rods.iter().copied().max().unwrap_or(0);
    (1..=longest)
        .map(|sale_length| {
            rods.iter()
                .filter(|&&rod| rod >= sale_length)
                .map(|&rod| {
                    let (pieces, leftover) = (rod / sale_length, rod % sale_length);
                    let cuts = if leftover > 0 { pieces } else { pieces - 1 };
                    let profit = f64::from(pieces * sale_length) * sale_price
                        - f64::from(cuts) * cost_per_cut;
                    profit.max(0.0)
                })
                .sum::<f64>()
        })
        .fold(0.0, f64::max)
}

/**
 * Tests: Go's cases from go/dsa/dp/rod_cutting_test.go, plus a check of the
 * table against plain recursion.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_profit_rod_cutting_cases() {
        // same cases as Test_maxProfitRodCutting in go/dsa/dp/rod_cutting_test.go
        let cases: [(usize, &[i32], i32); 6] = [
            (8, &[1, 5, 8, 9, 10, 17, 17, 20], 22), // cut into 2 + 6: 5 + 17
            (1, &[10], 10),
            (4, &[1, 2, 3, 10], 10), // length 4 unsplit earns 10
            (4, &[3, 3, 3, 3], 12),  // four pieces of length 1
            (4, &[2, 5, 6, 7], 10),  // 2 + 2: 5 + 5
            (0, &[1, 5, 8, 9], 0),
        ];
        for (length, price, want) in cases {
            assert_eq!(
                max_profit_rod_cutting(length, price),
                want,
                "{length} {price:?}"
            );
        }
    }

    #[test]
    fn max_profit_rod_cutting_matches_recursion() {
        // every first piece, then the best of the rest, without a table
        fn best(length: usize, price: &[i32]) -> i32 {
            (1..=length)
                .map(|piece| price[piece - 1] + best(length - piece, price))
                .max()
                .unwrap_or(0)
        }
        let mut state: u64 = 8;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..100 {
            let price: Vec<i32> = (0..1 + next(9)).map(|_| 1 + next(30) as i32).collect();
            assert_eq!(
                max_profit_rod_cutting(price.len(), &price),
                best(price.len(), &price),
                "{price:?}"
            );
        }
    }

    #[test]
    fn max_total_profit_cases() {
        // same cases as Test_maxTotalProfit in go/dsa/dp/rod_cutting_test.go
        let cases: [(&[i32], f64, f64, f64); 5] = [
            (&[6], 3.0, 4.0, 18.0),    // sell the whole rod
            (&[3, 7], 1.0, 2.0, 7.0),  // length 7: rod 3 is skipped, rod 7 sold whole
            (&[5], 1.0, 10.0, 5.0),    // cuts cost too much
            (&[4, 6], 2.0, 1.0, 17.0), // length 2: 7 + 10
            (&[2], 1.0, 0.0, 2.0),     // rod shorter than the longer sale lengths
        ];
        for (rods, sale_price, cost_per_cut, want) in cases {
            let got = max_total_profit(rods, sale_price, cost_per_cut);
            assert!((got - want).abs() < 1e-9, "{rods:?}: {got} != {want}");
        }
    }
}
