use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /*
     * 465. Optimal Account Balancing
     *
     * Greedy (sorted/heap) does not guarantee minimal transactions.
     *
     * DFS works because it explores all possible pairings.
     * translated from go/dsa/backtracking/optimal_account_balancing_alt.go
     */
    pub fn min_transfers_alt(transactions: Vec<Vec<i32>>) -> i32 {
        let mut balance: HashMap<i32, i32> = HashMap::new();
        for t in &transactions {
            let (from, to, amount) = (t[0], t[1], t[2]);
            *balance.entry(from).or_default() -= amount;
            *balance.entry(to).or_default() += amount;
        }

        // collect non-zero balances
        let mut debts: Vec<i32> = balance.into_values().filter(|&v| v != 0).collect();

        fn dfs(debts: &mut [i32], mut start: usize) -> i32 {
            // skip settled accounts
            while start < debts.len() && debts[start] == 0 {
                start += 1;
            }
            if start == debts.len() {
                return 0;
            }

            let mut res = i32::MAX;
            for i in start + 1..debts.len() {
                // only settle opposite signs
                if debts[start] * debts[i] < 0 {
                    debts[i] += debts[start]; // settle start with i
                    res = res.min(1 + dfs(debts, start + 1));
                    debts[i] -= debts[start]; // backtrack

                    // pruning: avoid duplicate states
                    if debts[i] + debts[start] == 0 {
                        break;
                    }
                }
            }
            res
        }

        dfs(&mut debts, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn min_transfers_alt() {
        // same cases as Test_minTransfersAlt in go/dsa/backtracking/optimal_account_balancing_alt_test.go,
        // then two independent zero-sum pairs
        let cases: &[(&str, &[[i32; 3]], i32)] = &[
            ("leetcode_example_1", &[[0, 1, 10], [2, 0, 5]], 2),
            (
                "leetcode_example_2",
                &[[0, 1, 10], [1, 0, 1], [1, 2, 5], [2, 0, 5]],
                1,
            ),
            ("already_settled", &[[0, 1, 5], [1, 0, 5]], 0),
            (
                "three_person_cycle",
                &[[0, 1, 10], [1, 2, 10], [2, 0, 10]],
                0,
            ),
            ("single_transaction", &[[0, 1, 100]], 1),
            ("two_pairs", &[[0, 1, 3], [2, 3, 7]], 2),
        ];
        for &(name, transactions, want) in cases {
            let transactions = transactions.iter().map(|t| t.to_vec()).collect();
            assert_eq!(
                Solution::min_transfers_alt(transactions),
                want,
                "case {name}"
            );
        }
    }
}
