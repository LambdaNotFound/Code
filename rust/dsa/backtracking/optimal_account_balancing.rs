use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 465. Optimal Account Balancing
     *
     * Given a list of transactions between a group of people,
     * return the minimum number of transactions required to settle the debt.
     *
     * Input: [[0,1,10], [2,0,5]]
     * Output: 2
     *
     * Input: [[0,1,10], [1,0,1], [1,2,5], [2,0,5]]
     * Output: 1
     * Person #1 only needs to give person #0 $4, and all debt is settled.
     *
     * Reduce to net balances, then settle the first unsettled balance against
     * every later one of opposite sign and keep the best.
     * translated from go/dsa/backtracking/optimal_account_balancing.go
     */
    pub fn min_transfers(transactions: Vec<Vec<i32>>) -> i32 {
        fn dfs(balances: &mut [i32], start: usize) -> i32 {
            // skip already-settled balances
            let Some(start) = (start..balances.len()).find(|&i| balances[i] != 0) else {
                return 0; // base case: all balances settled
            };

            let mut result = i32::MAX;
            for j in start + 1..balances.len() {
                // pruning: skip same sign — can't settle debt with debt
                if balances[start].signum() == balances[j].signum() {
                    continue;
                }

                balances[j] += balances[start]; // settle balances[start] against balances[j]
                result = result.min(1 + dfs(balances, start + 1));
                balances[j] -= balances[start]; // undo

                // perfect cancellation — can't do better
                if balances[j] + balances[start] == 0 {
                    break;
                }
            }
            result
        }

        dfs(&mut net_balances(&transactions), 0)
    }

    // Bitmask DP alternative: a group of people whose balances sum to zero
    // settles internally in (size - 1) transfers. dp[mask] is the fewest
    // transfers that settle everyone in mask, built from a zero-sum submask
    // plus dp of the rest. Walking every submask of every mask is O(3^n).
    pub fn min_transfers_dp(transactions: Vec<Vec<i32>>) -> i32 {
        let balances = net_balances(&transactions);
        let n = balances.len();
        let total = 1usize << n; // 2^n subsets

        // precompute each subset's sum from the subset without its lowest bit
        let mut subset_sum = vec![0i32; total];
        for mask in 1..total {
            let low = mask.trailing_zeros() as usize;
            subset_sum[mask] = subset_sum[mask & (mask - 1)] + balances[low];
        }

        let mut dp = vec![i32::MAX; total];
        dp[0] = 0;
        for mask in 1..total {
            let mut sub = mask;
            while sub > 0 {
                // every non-empty submask of mask; it must sum to 0 to settle internally
                if subset_sum[sub] == 0 && dp[mask ^ sub] != i32::MAX {
                    dp[mask] = dp[mask].min(dp[mask ^ sub] + sub.count_ones() as i32 - 1);
                }
                sub = (sub - 1) & mask;
            }
        }
        dp[total - 1]
    }
}

/// Net balance per person, dropping everyone already settled. The order is a
/// HashMap's, so it varies between runs; neither search depends on it.
fn net_balances(transactions: &[Vec<i32>]) -> Vec<i32> {
    let mut balance: HashMap<i32, i32> = HashMap::new();
    for t in transactions {
        *balance.entry(t[0]).or_default() -= t[2]; // payer loses money
        *balance.entry(t[1]).or_default() += t[2]; // receiver gains money
    }
    balance.into_values().filter(|&b| b != 0).collect()
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn min_transfers() {
        // same cases as Test_minTransfers in go/dsa/backtracking/optimal_account_balancing_test.go,
        // then two hand-derived ones
        let cases: &[(&str, &[[i32; 3]], i32)] = &[
            ("leetcode_example_1", &[[0, 1, 10], [2, 0, 5]], 2),
            (
                "leetcode_example_2",
                &[[0, 1, 10], [1, 0, 1], [1, 2, 5], [2, 0, 5]],
                1,
            ),
            ("already_balanced", &[[0, 1, 5], [1, 0, 5]], 0),
            ("single_transaction", &[[0, 1, 100]], 1),
            ("three_person_chain", &[[0, 1, 10], [1, 2, 10]], 1), // 0 pays 2 directly
            (
                "three_person_cycle_all_equal",
                &[[0, 1, 10], [1, 2, 10], [2, 0, 10]],
                0,
            ),
            // two independent zero-sum pairs: settling them separately beats any chain
            ("two_pairs", &[[0, 1, 3], [2, 3, 7]], 2),
            // balances +5 +5 -3 -7: only all four sum to zero, so 4 - 1 = 3 transfers
            ("one_group_of_four", &[[2, 0, 3], [3, 0, 2], [3, 1, 5]], 3),
        ];
        for &(name, transactions, want) in cases {
            let transactions: Vec<Vec<i32>> = transactions.iter().map(|t| t.to_vec()).collect();
            assert_eq!(
                Solution::min_transfers(transactions.clone()),
                want,
                "dfs case {name}"
            );
            assert_eq!(
                Solution::min_transfers_dp(transactions),
                want,
                "dp case {name}"
            );
        }
    }
}
