# Two pointers

Use it when the input is sorted or can be sorted, when the answer is a pair or a triple, when an array must be compacted or partitioned in place, or when two sequences are walked together. It turns an O(n²) pair search into O(n).

| Variant | Go · Python/Rust | Invariant | Repo problems |
|---|---|---|---|
| Opposite ends | `PairWithSum` · `pair_with_sum` | every pair outside `[left, right]` is ruled out | 11, 167, 977 |
| Fix one, then pair | `ThreeSum` · `three_sum` | sorted; equal neighbors skipped | 15, 16 |
| Read/write compaction | `RemoveDuplicates` · `remove_duplicates` | `nums[:write]` is the kept prefix | 27, 80, 283 |
| Three-way partition | `SortColors` · `sort_colors` | less · equal · unseen · greater | 75 |
| Two sequences | `IsSubsequence` · `is_subsequence` | each pointer moves by its own rule | 408, 1570 |

**Cost:** O(n) per pass, O(1) space. 3Sum is O(n²) after an O(n log n) sort.

**Pitfalls**
- Rust: `right` is a `usize`, so `len() - 1` on an empty slice panics and `right -= 1` at 0 underflows. Start with `checked_sub(1)?`, or keep `right` exclusive the way `sort_colors` does.
- Dutch flag: after a swap with `high`, don't advance `mid`, because the value swapped in hasn't been examined yet.
- Python: `nums[:] = ...` changes the list in place, while `nums = ...` only rebinds the local name.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/two_pointers](../../../go/dsa/two_pointers/)
