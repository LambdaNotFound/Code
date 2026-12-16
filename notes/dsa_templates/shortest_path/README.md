# Shortest path

Use it for least-cost paths in weighted graphs or grids. With unit weights, plain [bfs](../bfs/) is simpler and faster.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Dijkstra | `Dijkstra` · `dijkstra` | min-heap, lazy deletion of stale entries | 743, 1514, 505, 499 |
| Minimax path on a grid | `MinimumEffortPath` · `minimum_effort_path` | Dijkstra with `max` in place of `+` | 1631, 778 |
| Bellman-Ford, ≤ k edges | `FindCheapestPrice` · `find_cheapest_price` | k+1 rounds, each relaxing from a copy | 787 |
| 0-1 BFS | `ZeroOneBFS` · `zero_one_bfs` | deque: 0-edges to the front, 1-edges to the back | — |

**Choosing**

| Weights | Algorithm | Time |
|---|---|---|
| all equal | BFS | O(V + E) |
| 0 or 1 | 0-1 BFS | O(V + E) |
| non-negative | Dijkstra | O((V + E) log E) |
| negative, or a limit on edges | Bellman-Ford | O(V · E), or O(k · E) |
| all pairs, small V | Floyd-Warshall, `d[i][j] = min(d[i][j], d[i][k] + d[k][j])` with k outermost | O(V³) |

Dijkstra also works for any path cost that never decreases as the path grows: the sum, the max edge (1631), or a product of probabilities ≤ 1 maximised with a max-heap (1514). 787 with Dijkstra needs (node, stops) as the state, since a cheaper path with more stops doesn't dominate.

**Pitfalls**
- Skip stale heap entries (`d > dist[u]`); otherwise a node's edges are relaxed once per push.
- Stop at the target when it is popped, not when it is pushed. Only a pop is final.
- Bellman-Ford with an edge limit must relax from the previous round's copy, or one round chains several edges and breaks the limit.
- Negative weights break Dijkstra silently.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/shortest_path](../../../go/dsa/shortest_path/)
