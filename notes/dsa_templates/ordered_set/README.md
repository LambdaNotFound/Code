# Ordered set

Use it when a changing collection must answer "nearest value at or above / below x", or give its min and max while arbitrary elements leave: sliding windows over values, interval booking, rank queries. A heap only offers the top and can't remove an arbitrary element cheaply.

| Variant | Go · Python · Rust | Key idea | Repo problems |
|---|---|---|---|
| Sorted multiset | `Multiset[T]` · `SortedMultiset` · `Multiset<T>` | floor, ceiling, min, max, remove one copy | — |
| Window + ceiling query | `ContainsNearbyAlmostDuplicate` · `contains_nearby_almost_duplicate` | nearest candidate is `ceiling(x − d)` | — |
| Window extremes | `LongestSubarray` · `longest_subarray` | shrink while max − min > limit | 1438 |
| Interval booking | `MyCalendar` | sorted by start; only the two neighbours can clash | — |

**What each language has**

| | Container | Insert / remove | Floor / ceiling |
|---|---|---|---|
| Go | sorted slice + `slices.BinarySearch` | O(n) shift | O(log n) |
| Python | list + `bisect` (`sortedcontainers.SortedList` where installed) | O(n) shift | O(log n) |
| Rust | `BTreeMap<T, count>` | O(log n) | `range(..=x).next_back()`, `range(x..).next()` |

The repo's Go TreeMap in [go/dsa/ordered_set](../../../go/dsa/ordered_set/) is a sorted key slice plus a map; [go/dsa/containers](../../../go/dsa/containers/) has a red-black tree for O(log n) inserts.

**Cost:** queries O(log n). Inserts and removes are O(n) on a slice or list (a memmove) and O(log n) on a tree.

**Pitfalls**
- A multiset must remove **one** copy: delete one list index, or decrement a count and drop the key only at zero.
- Floor with duplicates: binary search finds the first copy, so a hit returns x itself; a miss steps one left.
- Integer overflow on `x ± d` (220): widen to i64 in Rust.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/ordered_set](../../../go/dsa/ordered_set/)
