# Design

"Design a class that supports X, Y and Z in O(1)." The method is the same every time: **list the operations and their required costs, choose one structure per operation, then keep the structures in sync** in every method that mutates them.

| Template | Go · Python · Rust | Structures | Repo problems |
|---|---|---|---|
| LRU cache | `LRUCache` · `LRUCache` · `LruCache` | map + doubly linked list | 146, 1429 (`linked_hashmap.go`) |
| O(1) random pick | `RandomizedSet` · `RandomizedSet` · `RandomizedSet` | slice + value→index map, swap-remove | 380, 381 |
| Time-versioned map | `TimeMap` · `TimeMap` · `TimeMap` | map of append-only sorted histories | 981 |

**Other pairings in the repo:**

| Need | Structure | Problems |
|---|---|---|
| min/max alongside a stack | store `(value, min so far)` per entry | 155, 716 |
| most frequent, most recent first | map freq→stack + map value→freq | 895 |
| median of a stream | two heaps → [heap](../heap/) | 295 |
| counts in a sliding time window | queue, or circular buffer of `(time, count)` | 362 |
| prefix lookups, paths | trie of maps → [trie](../trie/) | 745, 588 |
| range sums, immutable | prefix sums → [prefix_sum](../prefix_sum/) | 303 |
| hash set/map from scratch | buckets of chains | 705, 706 |
| queue from stacks | in-stack + out-stack, refill when out is empty (amortized O(1)) | 232 |

**Pitfalls**
- Every mutating method must update **all** the structures. In LRU eviction the list node has to carry its key, or the map entry can't be deleted.
- Swap-remove: update the moved value's index before deleting the removed one, because they can be the same value.
- Go: LeetCode's stub is `func Constructor(capacity int) LRUCache` returning a value, with pointer-receiver methods; keep the stub's shape when pasting. `container/list` stores `any`, so assert the type on the way out.
- Rust: build linked structures as an arena, a `Vec` of nodes linked by index, not as `Rc<RefCell<>>` chains. The standard library has no RNG, so `random_below` derives one from `RandomState`; the `rand` crate is the usual choice.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/design](../../../go/dsa/design/)
