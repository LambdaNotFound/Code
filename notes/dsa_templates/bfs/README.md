# BFS

Use it for the **fewest steps** in an unweighted graph or grid, for distance from the nearest of many sources, and for a search over states ("minimum moves to turn X into Y"). With weighted edges, use [shortest_path](../shortest_path/).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Grid, level by level | `ShortestPathGrid` · `shortest_path_grid` | one round per distance; mark on enqueue | 1091, 1293 |
| Multi-source | `MultiSourceDistances` · `multi_source_distances` | every source starts at distance 0 | 542, 994, 417 |
| Implicit state graph | `ShortestPath` · `shortest_path` | generic state + `next` function | 127, 365, 815, 1197, 1293 |
| Bidirectional | `BidirectionalBFS` · `bidirectional_bfs` | grow the smaller frontier; stop when they touch | 127 |

**Modeling the state:** a state is everything that decides what moves come next. For 1293 that's `(r, c, eliminations left)`; for 815 it's a bus route rather than a stop; for 365 it's the pair of jug levels. Once the state is right, every one of these problems is `ShortestPath`.

**Cost:** O(V + E). For a grid, O(rows·cols·4). Bidirectional search cuts b^d down to about 2·b^(d/2).

**Pitfalls**
- Mark a node visited **when you enqueue it**. Marking on dequeue lets a node be enqueued many times, which can blow up the queue on dense grids.
- Python: use `collections.deque`, since `list.pop(0)` is O(n). Go: advance a head index or swap level slices; `queue = queue[1:]` works but keeps the whole backing array alive.
- Rust: `usize` coordinates go negative through `checked_add_signed`, which returns `None` there. Avoid casting back and forth to `isize`.
- Bidirectional search needs reversible moves. For a directed graph, the back side has to search reversed edges. It also grows from `goal` whether or not `goal` is a legal state, so 127 must return 0 before searching when `endWord` isn't in the list.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/bfs](../../../go/dsa/bfs/)
