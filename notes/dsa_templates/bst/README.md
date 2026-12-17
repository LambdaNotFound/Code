# BST

Use it whenever the tree is a binary search tree. Its in-order traversal is sorted, and every search can discard one side, so a question that is O(n) on a plain tree is O(h) here.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Validate | `IsValidBST` · `is_valid_bst` | pass `(low, high)` bounds down | 98 |
| Guided walk | `Successor` · `successor` | go left and remember, or go right | 285, 235 |
| Insert | `Insert` · `insert` | attach where the search falls off | `BST.Insert` (`bst_core.go`) |
| Delete | `Delete` · `delete` | 0 or 1 child: splice it in; 2 children: copy the successor, delete it | 450 |
| Build balanced | `SortedArrayToBST` · `sorted_array_to_bst` | the middle is the root | 108 |

The kth smallest (230) is the kth value of the in-order iterator in [binary_tree](../binary_tree/). Validation can use the same iterator, checking that each value exceeds the one before it.

**Cost:** O(h) for search, insert and delete, and O(n) for validate and build. h is O(log n) only when the tree is balanced; inserting sorted keys degrades it to O(n).

**Pitfalls**
- Comparing a node only with its children isn't enough. Bounds must come down from every ancestor (see the `invalid` test case).
- Sentinel bounds: LeetCode 98 values reach `INT_MIN` and `INT_MAX`. Go uses `math.MinInt` on 64-bit `int`, Python uses `±inf`, and Rust uses `Option` so that no sentinel exists at all.
- Rust: `take()` the child out, recurse on the owned value, then store the result. Holding `borrow_mut()` across a recursive call into the same node panics at runtime.
- Python: `nums[:mid]` copies the slice, so build with indices to keep 108 at O(n).

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/bst](../../../go/dsa/bst/)
