# Greedy

Use it when a locally best choice provably never hurts: a choice you can swap into any optimal solution without making it worse (the exchange argument). If you can't sketch that argument in two sentences, suspect DP instead. Jump Game is greedy, but Coin Change with arbitrary coins is not.

| Variant | Go · Python/Rust | Greedy choice | Repo problems |
|---|---|---|---|
| Farthest reach | `CanJump` · `can_jump` | extend the reach; fail when i passes it | 55 |
| Levels without a queue | `Jump` · `jump` | the next level ends at the farthest reach | 45, 1024 |
| Running balance | `CanCompleteCircuit` · `can_complete_circuit` | a deficit at i rules out every start up to i | 134 |
| Earliest end first | `EraseOverlapIntervals` · `erase_overlap_intervals` | keep the interval that frees up soonest | 435, 452 |
| Undo with a heap | `ScheduleCourse` · `schedule_course` | take everything; on a violation, drop the worst so far | 630, 621 |

Task Scheduler (621) is a counting formula, `max(n, (maxFreq-1)·(gap+1) + #maxFreq)`, or the same heap simulation.

**Sort by what?** Intervals for maximum non-overlap: sort by **end**. Merging intervals: sort by **start** ([array](../array/)). Deadlines: sort by deadline and keep a heap of the choices taken.

**Cost:** usually O(n) after an O(n log n) sort; the heap variant is O(n log n).

**Pitfalls**
- Greedy answers that pass the examples can still be wrong. Test against brute force on small random inputs, or have the exchange argument ready.
- Python's `heapq` is a min-heap, so push negated values to get a max-heap. Rust's `BinaryHeap` is a max-heap; wrap values in `Reverse` for a min-heap. Go needs a `heap.Interface` type.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/greedy](../../../go/dsa/greedy/)
