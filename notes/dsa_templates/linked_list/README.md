# Linked list

Linked list problems test pointer bookkeeping, not algorithms. Four moves cover almost all of them: **reverse**, **fast/slow**, **a fixed gap**, and **build behind a dummy head**. Harder problems chain the moves: Reorder List (143) is middle, then reverse the second half, then merge alternately.

| Move | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Reverse | `Reverse` · `reverse` | save next, point back, advance | 206, 24, 25, 234, 143 |
| Middle | `Middle` · `middle` | fast takes two steps per slow step | 876, 234, 148 |
| Cycle start | `DetectCycle` · `detect_cycle` | Floyd: meet, then walk from head and the meeting point together | 141 |
| Gap of n | `RemoveNthFromEnd` · `remove_nth_from_end` | lead starts n+1 ahead of trail | 19, 61 |
| Dummy + merge | `MergeTwo` · `merge_two` | the dummy removes every head special case | 21, 2, 328, 148 |

Copy List with Random Pointer (138) maps each original to its copy, the same move as [graph](../graph/)'s `CloneGraph`, or interleaves copies into the list. LRU Cache (146) is a doubly linked list plus a map; see [design](../design/).

**Cost:** O(n) time and O(1) extra space for each move.

**Pitfalls**
- Draw the three pointers (prev, cur, next) before writing code. Save `cur.Next` before overwriting it.
- Use a dummy head whenever the head itself might be removed or replaced.
- For a split, pick the middle you need: `fast = head` gives the second middle, `fast = head.Next` the first, which merge sort (148) needs so that the halves shrink.
- Rust: one owner per `Box` means no two `&mut` cursors and no cycles (LeetCode has no Rust stub for 141). Walk with `as_deref()`, own with `take()`, append with `Option::insert`. Dropping a 10⁵-node list recurses once per node and can overflow a test thread, so free it in a loop the way `to_vec` does.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/linked_list](../../../go/dsa/linked_list/)
