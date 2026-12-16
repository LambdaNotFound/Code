# Monotonic stack

Use it when each element needs its nearest greater or smaller neighbour, when a bar's span is bounded by the first lower bar on each side, or when a greedy pass may undo earlier choices that a later, better element replaces.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Next greater / smaller | `NextGreater` · `next_greater` | a pop answers the popped index | 739 |
| Span between lower bars | `LargestRectangle` · `largest_rectangle` | increasing stack; popped bar spans from new top to i | 84 |
| Basin filling | `Trap` · `trap` | decreasing stack; each pop fills one layer | 42 |
| Greedy removal | `RemoveDuplicateLetters` · `remove_duplicate_letters` | pop a larger top while it can still be taken later | 316 |

**Choosing the direction**

| Want for each x | Pop while | Answer |
|---|---|---|
| next greater | `top < x` | x answers each popped index |
| next smaller | `top > x` | x answers each popped index |
| previous greater | `top <= x` | the top left after popping |
| previous smaller | `top >= x` | the top left after popping |

**Duplicates:** with equal values, make the comparison strict on one side and non-strict on the other when counting subarrays by their min or max (907, 2104), or each subarray is counted twice.

**Cost:** O(n) time and space.

**Pitfalls**
- Store indices, not values, whenever widths or distances matter.
- Histogram: the trailing 0 sentinel flushes the stack; forgetting it leaves the increasing tail uncounted.
- Circular arrays (503): loop over 2n with `i % n` and push only in the first pass.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/mono_stack](../../../go/dsa/mono_stack/)
