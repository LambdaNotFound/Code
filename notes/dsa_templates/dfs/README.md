# DFS

Use it to visit every cell or node reachable from a start: count regions, measure them, label them, or check connectivity. Order doesn't matter, so DFS is the shortest code. When the question asks for the **fewest steps**, use [bfs](../bfs/) instead.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Count regions | `NumIslands` · `num_islands` | each unvisited start is a new region; sink it | 200, 733 |
| Measure regions | `MaxAreaOfIsland` · `max_area_of_island` | the fill returns what it measured | 695, 463, 827 |
| Graph components | `CountComponents` · `count_components` | adjacency list + visited | 323 |

Nested structures (339 Nested List Weight Sum, 341) are the same recursion over a tree that wasn't built explicitly: pass the depth down and sum on the way back. Cycle detection and ordering live in [topological_sort](../topological_sort/).

**Recursive or iterative?** Go: recursive, since goroutine stacks grow on demand. Python: iterative, because ~1000 frames is the recursion limit and a 300×300 grid can be 90 000 deep. Rust: iterative, because a 2 MiB test-thread stack overflows at that depth (`deep_region_does_not_overflow` tests it).

**Cost:** O(V + E), so O(rows·cols) for a grid. Space is O(V) for the visited set plus the stack.

**Pitfalls**
- Mark a cell **when you push it or enter it**, never after you pop it from a stack, or the same cell is pushed once per neighbor.
- Mutating the grid as the visited set is fine on LeetCode. Restore it, or copy it first, if the caller needs it intact.
- Edge lists for undirected graphs need both directions in the adjacency list.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/dfs](../../../go/dsa/dfs/)
