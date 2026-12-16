# Monotonic queue

Use it when a sliding window needs its maximum or minimum at every step, or when a DP transition takes the best of the last k states (1696, 1425). A heap does the same in O(n log n); the deque does it in O(n).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Fixed window max | `MaxSlidingWindow` · `max_sliding_window` | indices, values decreasing; drop the front when it leaves the window | 239 |
| Variable window, max and min | `LongestSubarray` · `longest_subarray` | two value deques; shrink left until max − min fits | 1438 |
| Deque over prefix sums | `ShortestSubarray` · `shortest_subarray` | increasing prefix indices; the front pops once it has answered | — |

**The invariant:** before pushing x, pop every back element that x beats (for a max, everything ≤ x). Such an element is older and no better, so it can never be the window's answer again.

**Indices or values:** store indices when the window is fixed by position, since the front's age decides when it leaves. Store values (duplicates kept) when the left edge moves on its own, and pop the front only when it equals the value leaving. 1438 is also in [ordered_set](../ordered_set/), solved with a sorted multiset.

**Cost:** O(n) time, O(k) space; every index is pushed and popped at most once.

**Pitfalls**
- Pop with `<` or `<=`? For a value deque that the left edge pops by equality, keep duplicates (pop only strictly smaller). For an index deque either works.
- 862 has negative numbers, so a plain two-pointer window is wrong; that is why it runs over prefix sums.
- Go: `q = q[1:]` pops the front; don't `copy` the slice down, which is O(k) per pop.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/mono_queue](../../../go/dsa/mono_queue/)
