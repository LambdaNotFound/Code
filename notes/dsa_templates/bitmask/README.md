# Bitmask

Use it when n ≤ ~20 and the state is **which items are used so far**, as in "visit every node once", "assign each task to one worker", or "split into k groups". The set becomes an integer, bit i means item i is in, and DP runs over the 2ⁿ masks.

| Variant | Go · Python/Rust | State | Repo problems |
|---|---|---|---|
| Path over a subset | `ShortestTour` · `shortest_tour` | `dp[mask][last]` | TSP (`tsp.go`) |
| Fill groups | `CanPartitionKSubsets` · `can_partition_k_subsets` | `dp[mask]` = fill of the open group | (none in the repo) |
| Split into two sets | `Submasks` · `submasks` | `sub = (sub-1) & mask` | 465 (DP alternative to backtracking) |

**Operations:** `mask >> i & 1` tests bit i, `mask | 1<<i` adds item i, `mask & (mask-1)` drops the lowest item, `(1<<n) - 1` is the full set, and `bits.OnesCount` / `bit_count()` / `count_ones()` give the size.

**Cost:** 2ⁿ masks times the work per mask, so O(2ⁿ·n²) for a path. Enumerating the submasks of every mask is O(3ⁿ), not 4ⁿ: each item is outside the mask, in the mask only, or in both mask and submask.

**Pitfalls**
- Iterate masks in increasing order. Adding a bit always makes a larger number, so every state is final before any transition reads it.
- Python is too slow for 2ⁿ·n² at n ≈ 16–20 without care. Recursion with `@cache` over `(mask, last)` visits only reachable states.
- Rust: `1 << n` defaults to `i32`, so write `1usize << n` when it sizes a `Vec`. The `u32::MAX` sentinel must be checked before adding to it, or the addition overflows.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/bitmask](../../../go/dsa/bitmask/)
