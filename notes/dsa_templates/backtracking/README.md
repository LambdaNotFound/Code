# Backtracking

Use it when the question asks for **all** subsets, orderings, combinations or placements, or whether any one exists, and the search space is small (n ≲ 20). Each step does three things: choose (push onto `path`), explore (recurse), un-choose (pop).

| Variant | Go · Python/Rust | Branching rule | Repo problems |
|---|---|---|---|
| Subsets / combinations | `SubsetsWithDup` · `subsets_with_dup` | next index from `start`; skip equal neighbors at one depth | 78, 90, 77, 17, 22 |
| Permutations | `PermuteUnique` · `permute_unique` | any unused index; a twin only after its left twin | 46, 47 |
| Target sum | `CombinationSum` · `combination_sum` | recurse with `i` to reuse a candidate, `i+1` to not | 39, 40 |
| Grid path | `Exist` · `exist` | mark the cell, try 4 neighbors, restore it | 79, 212 |
| Constraint placement | `TotalNQueens` · `total_n_queens` | one per row; O(1) conflict sets | 51, 37, 465 |

**Choosing a variant:** does order matter? Permutations if yes, subsets if no. Can an element repeat? Then recurse with `i` rather than `i+1`. Are there duplicate values? Sort first and skip equal neighbors.

**Cost:** subsets O(n·2ⁿ), permutations O(n·n!). Pruning decides the real cost, so stop early on sorted input.

**Pitfalls**
- Record a **copy** of the path: `slices.Clone(path)` in Go, `path[:]` in Python, `path.clone()` in Rust. Without it, every result aliases the same buffer.
- Go: `path = path[:len(path)-1]` reuses the backing array, which is exactly why the copy above is needed.
- Rust: closures can't call themselves, so use an inner `fn` with `&mut` state, or a struct as `total_n_queens` does.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/backtracking](../../../go/dsa/backtracking/)
