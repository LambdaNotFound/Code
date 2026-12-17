# Array

Use it for interval problems (merge, intersect, count overlaps), for "find the missing or duplicate value in 1..n" in O(1) space, and for in-place rearrangement.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Merge intervals | `Merge` · `merge` | sort by start; extend the last one or open a new one | 56, 57, 435, 252, 759 |
| Intersect two lists | `Intersect` · `intersect` | overlap = `[max starts, min ends]`; advance the earlier end | 986, 1229 |
| Sweep line | `MaxOverlap` · `max_overlap` | +1/−1 events, ends before starts on a tie | 253, 1094 |
| Cyclic sort | `FirstMissingPositive` · `first_missing_positive` | value `v` belongs at index `v-1` | 41 |
| Reverse to rotate | `Rotate` · `rotate` | reverse all, then each part | 189 |

Summary Ranges (228) and Missing Ranges (163) are single scans with no reusable shape beyond a start pointer.

**Cost:** an interval sort is O(n log n) and everything else is O(n). Merge needs O(n) output space; cyclic sort and rotation use O(1).

**Pitfalls**
- Decide whether touching intervals overlap. `[1,5]` and `[5,10]` merge for 56 but don't clash for 252/253, so the overlap test or the tie order changes.
- Cyclic sort: when you swap `nums[i]` with `nums[nums[i]-1]` in Python, compute the target index first; `a[i], a[a[i]-1] = ...` assigns `a[i]` before it evaluates the second target.
- Go: `append(merged, iv)` would alias the caller's inner slice and then mutate it. Copy it.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/array](../../../go/dsa/array/)
