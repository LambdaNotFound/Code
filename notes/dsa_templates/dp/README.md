# Dynamic programming

Use it when a problem asks for a count, a minimum or maximum, or a yes/no over a sequence of choices, and the same subproblem comes up again and again ("the best for the first i items", "the answer for s[i..j]"). If greedy choices can be wrong and brute force branches exponentially over overlapping subproblems, it is DP.

This folder is a deep dive. [template](template.go) teaches the method on one problem solved five ways; each other file is one family of state shapes.

## The method

Work these in order; write them down before any code.

1. **State.** Say in words what one value means: "`best(i)` = the most money from the first i houses". Most DP bugs are a vague state.
2. **Transition.** Ask what the *last* decision was. House i−1 is robbed or not: `best(i) = max(best(i−1), best(i−2) + nums[i−1])`.
3. **Base cases.** The states the transition can't reach: `best(0) = 0`, `best(1) = nums[0]`.
4. **Order.** Top-down recursion finds it for you. Bottom-up must compute every input of a state before the state.
5. **Answer.** Name the state that answers the question: `best(n)` here, but often the max over all states (53, 300).
6. **Space.** If a state reads only the previous row or the last few steps, keep only those.

[template](template.go) runs this on House Robber (198):

| Version | Go · Python/Rust | Time | Space | What it shows |
|---|---|---|---|---|
| Plain recursion | `RobNaive` · `rob_naive` | O(φⁿ) | O(n) stack | the recurrence is the spec |
| Top-down | `RobMemo` · `rob_memo` | O(n) | O(n) memo + stack | add a cache, change nothing else |
| Bottom-up | `RobTable` · `rob_table` | O(n) | O(n) | loops in dependency order |
| Constant space | `Rob` · `rob` | O(n) | O(1) | keep only what the transition reads |
| Reconstruction | `RobHouses` · `rob_houses` | O(n) | O(n) | walk the table back to recover the choices |

All three languages test every version against the naive one on every small array.

## Top-down or bottom-up

| | Top-down (memoized recursion) | Bottom-up (table) |
|---|---|---|
| Writing it | the recurrence as recursion, plus a cache | loops in an order that respects dependencies |
| States computed | only the reachable ones | all of them |
| Order | automatic | yours to get right |
| Space | memo + recursion stack | table, often shrinkable to a row or two variables |
| Depth limits | Python stops near 1000 frames; Go and Rust use stack | none |
| Best for | sparse or oddly ordered states: intervals, bitmasks, digits, trees, game states | dense states, long chains, space optimization |

**Converting top-down to bottom-up:** the recursion's parameters become the table's indices, the base cases are filled first, and the loops run opposite to the direction of the recursive calls (calls go to smaller i, so loop i upward). Language helpers for the top-down side are in [memoization](../memoization/): Go's `Memo[K, V]`, Python's `functools.cache`, Rust's nested `fn` with `&mut` memo.

## Shrinking space

- Reads only `dp[i−1]` and `dp[i−2]`: two variables (`Rob`, `DecodeWays`).
- A 2-D table that reads the row above and the cell to the left: one row (`UniquePathsWithObstacles`, `MinPathSum`).
- Also reads the up-left cell: one row plus a saved `diag`, since that value is overwritten first (`MinDistance`, `MaximalSquare`).
- 0/1 knapsack: one row, capacity loop **descending**; unbounded knapsack: **ascending** (`Knapsack01`, `CoinChange`).
- Several states per step: update them all from the previous step at once, with tuple assignment (`MaxProfitCooldown`).
- Reconstructing the choices needs the full table; compress only when the value alone is asked for.

## Families

| Family | File | State | Templates (Go · Python/Rust) | Repo problems |
|---|---|---|---|---|
| Linear | [linear](linear.go) | dp[i] over a prefix or ending at i | `DecodeWays`, `MaxSubArray` (Kadane), `MaxProduct`, `WordBreak` | 198, 213, 91, 53, 152, 139, 140, 55, 45 |
| Knapsack | [knapsack](knapsack.go) | dp[capacity] over items | `Knapsack01`, `CanPartition`, `FindTargetSumWays`, `CoinChange`, `CountCombinations`, `CountOrderings` | 416, 494, 322, 518, 377, 39 |
| Two sequences | [sequences](sequences.go) | dp[i][j] over `a[:i]`, `b[:j]`; for LIS, dp[i] ends at i | `LongestCommonSubsequence`, `LCSString`, `MinDistance`, `IsMatch`, `LengthOfLIS` | 1143, 718, 44, 300, 1048 |
| Grid | [grid](grid.go) | dp[r][c] from above and left | `UniquePathsWithObstacles`, `MinPathSum`, `MaximalSquare` | 62, 64, 221 |
| Interval | [interval](interval.go) | dp[i][j] over `s[i..j]` | `CountSubstrings`, `LongestPalindromeSubseq`, `MaxCoins` | 647, 5 |
| State machine | [state_machine](state_machine.go) | a few named states per step | `MaxProfitCooldown`, `MaxProfitFee`, `MaxProfitK` | 121 |
| Tree | [tree](tree.go) | a tuple per subtree | `RobTree` | — |
| Digit | [digit](digit.go) | (position, tight, property) | `CountDigitOne` | — |
| Bitmask | [../bitmask](../bitmask/) | dp[mask][last] over subsets | `ShortestTour`, `CanPartitionKSubsets` | TSP |

Python modules and Rust submodules use the same file names (`linear.py`, `linear.rs`, …).

Problems in `go/dsa/dp/` outside these families: 787 (Bellman-Ford, see [shortest_path](../shortest_path/)), 1235 (sort jobs by end time, then linear DP with a binary search for the last compatible job), 403 (a map from each stone to the jump sizes that reach it).

## Recognising the family

| The problem says | Try |
|---|---|
| "first i elements", "ending at index i", steps of 1 or 2 | linear |
| a budget or capacity, "subset sums to", "number of ways to make" | knapsack |
| two strings or arrays, "edit", "common", "match" | two sequences |
| moves right and down on a grid | grid (moves in all four directions: [shortest_path](../shortest_path/)) |
| "substring i..j", merge, burst, split, cut | interval |
| days with buy, sell, hold, cooldown, at most k transactions | state machine |
| a tree, "no two adjacent", cover every node | tree |
| "how many integers ≤ n have …" | digit |
| n ≤ 20 and "visit all", "assign each" | bitmask |
| longest chain under an order | LIS (sort first if the order is 2-D, 354) |

## Pitfalls

- **Vague state.** If you can't say in one sentence what `dp[i][j]` means, the transition will be wrong.
- **Answer location.** Kadane and LIS answer with the max over all i, not `dp[n−1]`.
- **Loop direction.** 0/1 knapsack down, unbounded up; interval DP with i descending or by length; combinations vs orderings swap the loops.
- **Padding.** Give sequence tables a row and column for the empty prefix (`len+1`), so the base case is row 0 and no index goes negative.
- **Sentinels.** `MaxInt + 1` overflows in Go and Rust: use `MaxInt/2`, `Option` (Rust) or `math.inf` (Python), and check the sentinel before adding to it.
- **Python grids.** `[[0]*m]*n` aliases one row n times; build rows with a comprehension.
- **Recursion depth.** Top-down depth equals the longest chain of states. In Python, past about 1000, go bottom-up or use an explicit stack (as `rob_tree` does).
- **Memo correctness.** The cached value must depend only on the key. A mutable path or visited set captured in a closure breaks memoization.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/dp](../../../go/dsa/dp/)
