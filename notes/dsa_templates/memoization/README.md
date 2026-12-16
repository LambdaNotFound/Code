# Memoization

Use it when the recurrence is easy to write top-down and only some states are ever reached, or when the state order for a bottom-up table is awkward (intervals, game trees, bitmasks). The same problems solved as tables are in [dp](../dp/).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Generic memo | `Memo[K, V]` · `functools.cache` | wrap any recursive function; key is any comparable value | — |
| 1-D dense state | `ClimbStairs` · `climb_stairs` | slice memo, sentinel or `Option` for "not computed" | 70 |
| Index over a string | `WordBreak` · `word_break` | state = start index; tri-state memo for boolean answers | — |
| 2-D state | `UniquePaths` · `unique_paths` | key is `[2]int` (Go), two args (Python), `(usize, usize)` (Rust) | — |

**Recipe:** name the state (what the call needs to know), write the base cases, write the transition, cache by state. Cost = number of states × work per state.

**Language notes**
- Go: a slice beats a map for dense integer states. `Memo` costs a map lookup per call but takes any comparable key.
- Python: `@cache` on a nested function. Its arguments must be hashable, so pass tuples, not lists.
- Rust: closures can't recurse, so use a nested `fn` with `memo: &mut`. Don't hold `HashMap::entry` across the recursive call.

**Pitfalls**
- A sentinel must be a value no real answer takes. Answers that can be 0 or false need `-1`, `Option`, or a tri-state.
- Recursion depth equals the longest chain of states. Past about 1000 frames in Python, or deep chains on a Rust test thread, switch to bottom-up.
- State that leaks in through a closure (a mutable path, a visited set) breaks memoization: the cached answer must depend only on the key.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/memoization](../../../go/dsa/memoization/)
