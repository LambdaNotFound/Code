# Divide and conquer

Use it when a problem splits into independent halves whose answers combine cheaply: sorting, selecting the kth element, counting pairs that cross a split point, or building a balanced structure from a sorted range. The cost follows from the recurrence T(n) = a·T(n/b) + f(n).

| Variant | Go · Python/Rust | Where the work is | Repo problems |
|---|---|---|---|
| Merge sort | `MergeSort` · `merge_sort` | combine: merge two sorted halves | 148 |
| Quicksort | `QuickSort` · `quick_sort` | split: partition around a pivot | 148 (`quick_sort.go`) |
| Quickselect | `QuickSelect` · `quick_select` | split, then keep one side | 215 |

Building a balanced BST from sorted input (108, 109) is the same split at the middle; see [bst](../bst/). Merging k lists pairwise (23) is merge sort's combine step applied to lists.

**Cost:** merge sort is T(n) = 2T(n/2) + O(n) = O(n log n), with O(n) extra space. Quicksort is the same in expectation, O(n²) in the worst case, and in place. Quickselect is T(n) = T(n/2) + O(n) = O(n) expected.

**Pitfalls**
- A fixed pivot (first, last or middle) hits O(n²) on sorted or adversarial input. Pick it at random.
- Two-way partitioning degrades to O(n²) when values repeat; `[7]*1000` is the test. A three-way partition puts all the equal values in the middle in one pass.
- Python: recursing only on the smaller side and looping on the larger bounds the depth at O(log n), so `quick_sort` stays under the recursion limit.
- Rust: `nums = &mut nums[..lt]` narrows the slice in a loop without copying. The standard library has no RNG; `random_below` derives one from `RandomState`. Outside interviews, use `select_nth_unstable(k)`.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/divide_and_conquer](../../../go/dsa/divide_and_conquer/)
