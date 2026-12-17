# Binary search

Use it when the input is sorted or rotated, or when you are asked for the minimum or maximum value that makes a condition hold and that condition is monotone ("if speed k works, every speed above k works"). The second case is **binary search on the answer**, and it is the variant interviews ask most.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Lower bound | `LowerBound` · `lower_bound` | first index where the predicate turns true | 34, 704, 278, 74, 229, 475, 1235 |
| Search on the answer | `FirstTrue` · `first_true` | guess a value, test it with a feasibility check | 778 |
| Rotated search | `SearchRotated` · `search_rotated` | one half is always sorted | 33, 81 |
| Rotated minimum | `FindMinRotated` · `find_min_rotated` | compare `mid` with the right end | 153, 154 |

**One template:** write every search as "first index where a monotone predicate becomes true" on a half-open `[lo, hi)`. Exact match, last ≤ x (`lower_bound(x+1) - 1`) and minimize-the-maximum all reduce to it, so there's no `lo <= hi` versus `lo < hi` question to settle each time.

**Cost:** O(log n) probes, so search on the answer costs O(log(range) · cost of the check).

**Pitfalls**
- Go and Rust can overflow on `(lo+hi)/2`; write `lo + (hi-lo)/2`. Python ints don't overflow.
- Rust: an inclusive `hi = len - 1` underflows on an empty slice, and `hi = mid - 1` underflows at 0. Use half-open ranges.
- Duplicates in rotated arrays (81, 154) push the worst case to O(n). Say so in the interview.
- Standard library: `sort.Search` and `slices.BinarySearch` (Go), `bisect_left` and `bisect_right` with `key=` (Python 3.10+), `partition_point` and `binary_search` (Rust).

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/binary_search](../../../go/dsa/binary_search/)
