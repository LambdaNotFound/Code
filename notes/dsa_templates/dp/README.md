# Dynamic programming

Use it when a problem asks for a count, a minimum/maximum or a yes/no over choices, and the same subproblem recurs ("the best for the first i items", "the answer for s[i..j]"). Work through four questions in order: **state** (what dp[...] means, in words), **base case**, **transition** (how one state comes from smaller ones), and **order** (iterate so that every input to a state is computed before the state).

| Shape | Go · Python/Rust | State | Order | Repo problems |
|---|---|---|---|---|
| Linear | `Rob` · `rob` | best for the first i | i ascending; often two variables | 198, 213, 91, 53, 152, 121, 55 |
| Unbounded knapsack, min | `CoinChange` · `coin_change` | fewest items for amount a | a ascending | 322 |
| Unbounded knapsack, count | `CountCombinations` · `count_combinations` | ways to make a | items outside = combos; amounts outside = orderings | 518, 377, 39 |
| 0/1 knapsack | `CanPartition` · `can_partition` | can a subset reach s | capacity **descending** | 416, 494 |
| Two sequences | `LongestCommonSubsequence` · `longest_common_subsequence` | answer for `a[:i]`, `b[:j]` | row by row | 1143, 718, 44, 1048 |
| Interval | `CountSubstrings` · `count_substrings` | answer for `s[i..j]` | i descending (or by length) | 647, 5 |
| LIS | `LengthOfLIS` · `length_of_lis` | smallest tail per length | binary search per value | 300 |
| Grid | (two-sequence shape) | best to reach `(i, j)` | row by row, one rolling row | 62, 64, 221 |

Problems in `dp/` that use other templates: 787 (Bellman-Ford, [shortest_path](../shortest_path/)), 1235 (sort + binary search on the previous compatible job), 403 (map of reachable jump sizes per stone), 139/140 (word break: linear over prefixes; 140 enumerates with memo).

**Shrinking space:** if row i reads only row i-1, keep one row. A 0/1 knapsack then has to run its capacity loop backward so it doesn't reuse the current item, while an unbounded knapsack runs forward precisely so it can.

**Pitfalls**
- Python: `[[0]*m]*n` aliases one row n times. Build rows with a comprehension.
- Sentinels: `MaxInt + 1` overflows in Go and Rust. Use `MaxInt/2` (Go), `Option`/`None` (Rust) or `math.inf` (Python), and test for the sentinel before adding to it.
- Off-by-one: give two-sequence tables a padding row and column (size `len+1`) so the empty prefix is the base case and no index goes negative.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/dp](../../../go/dsa/dp/)
