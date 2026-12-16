# Simulation

Use it when the problem spells out a process step by step and the work is to model its state exactly: buffers, boards, robots, clocks. There is rarely a trick; the bugs are in state that leaks between steps.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Buffered reader | `Reader` | leftover chunk bytes in `buf[head:size]` survive between calls | 157, 158 |
| In-place automaton | `GameOfLife` · `game_of_life` | spare bit for the next state, shift at the end | — |
| Direction vectors | `IsRobotBounded` · `is_robot_bounded` | heading indexes clockwise `dirs`; turn = ±1 mod 4 | — |

**Recipe:** write down the full state first (positions, headings, buffers, time), then one function that advances it by a step. Test the step on its own before looping it.

**Cost:** usually O(steps × work per step). When steps run to 10^9, look for a cycle in the state (957, prison cells) or a closed form (1041's four-pass argument).

**Pitfalls**
- 158: a read that ends mid-chunk must keep the rest for the next call; 157 is called once, so it may drop it.
- Updating a board in place while reading neighbours: read the old state through a mask (`cell & 1`) or work on a copy.
- Left turns: `(d - 1) % 4` is -1 in Go and underflows a Rust `usize`; use `(d + 3) % 4`. Python's `%` is already non-negative.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/simulation](../../../go/dsa/simulation/)
