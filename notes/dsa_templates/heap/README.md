# Heap

Use it when you repeatedly need the current smallest or largest item while items keep arriving: top k, the next event in time order, merging sorted streams, or a median that has to stay current.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Typed heap (Go) | `Heap[T]` | one generic wrapper over `container/heap` | (all of the below) |
| Top k | `KthLargest` · `kth_largest` | a size-k min-heap holds the k largest | 215, 347, 692, 973 |
| k-way merge | `MergeKSorted` · `merge_k_sorted` | one cursor per input, keyed by current value | 23, 632 |
| Two heaps | `MedianFinder` · `MedianFinder` | max-heap low half, min-heap high half | 295, 480 |

Event simulations (1942 Smallest Unoccupied Chair, 621 Task Scheduler, 3408 Task Manager) keep one heap of busy items keyed by free time and another of free items keyed by id. Pop everything that has become free before you handle each event.

**Opposite heap for top k:** the **k largest** go in a **min**-heap, because the heap top is the weakest member and the one to evict. Use a max-heap for the k smallest.

**Cost:** push and pop are O(log n), peek is O(1), and heapify is O(n). Top k is O(n log k), cheaper than sorting when k ≪ n. Quickselect ([divide_and_conquer](../divide_and_conquer/)) is O(n) expected but needs all the data up front.

**Pitfalls**
- Go: `container/heap` needs five methods. `Heap[T]` writes them once, so problems supply only a `less` function. Use `Fix(i)` after changing a priority in place.
- Python: `heapq` is a min-heap only, so negate keys for max (or use `heapq.heappush_max` on 3.14+). A tuple whose first fields tie compares the next field, so add an index before any field without a defined order, such as a `ListNode`.
- Rust: `BinaryHeap` is a max-heap. `Reverse(x)` flips it, and `Reverse((key, i))` orders by key with i as the tie-breaker. `f64` isn't `Ord`; scale to an integer or use `total_cmp` in a newtype.
- 480 (Sliding Window Median): heaps can't delete from the middle. Remove lazily with a pending-deletions map, or use an [ordered_set](../ordered_set/).

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/heap](../../../go/dsa/heap/)
