# Union-find

Use it for connectivity while edges are only added: counting components, detecting the edge that closes a cycle, grouping equivalent items (accounts, similar strings, equal letters), Kruskal's minimum spanning tree, and offline queries sorted by a threshold.

| Variant | Go · Python · Rust | Key idea | Repo problems |
|---|---|---|---|
| Array DSU | `DSU` · `DSU` · `Dsu` | path halving + union by size; `Union` reports a merge | 323 |
| Keyed DSU | `MapDSU[T]` · `KeyedDSU` · `KeyedDsu<K>` | keys added on first sight (Rust maps keys to indices) | 839, 128 |
| Tree check | `ValidTree` · `valid_tree` | n − 1 edges and no failed union | 261 |
| Cycle edge | `FindRedundantConnection` · `find_redundant_connection` | the first union that fails | — |
| Weighted DSU | `CalcEquation` · `calc_equation` | each node stores its ratio to its parent | — |

1061 in the repo unions letters with the smaller letter always as the root, so each root is its set's smallest member.

**Kruskal (1584, 1135):** sort edges by weight and keep each edge whose `Union` succeeds; stop after n − 1.

**Union-find or DFS/BFS?** For a fixed graph, one DFS counts components just as well. Union-find wins when edges arrive over time (305, 1101), when you need the edge that joins two components, or when items are grouped by a relation rather than given as a graph.

**Cost:** O(α(n)) per operation with both optimisations; O(log n) with only one of them. Space O(n).

**Pitfalls**
- Compare roots (`Find(a) == Find(b)`), never `parent[a] == parent[b]`.
- 1-indexed nodes (684): allocate n + 1.
- Weighted DSU: compress the path and multiply the ratios together, in the same step; and union the roots with the ratio derived from both sides' weights.
- Union-find can't delete an edge. Reverse the process (add edges backwards in time) when the problem removes them (803).

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/union_find](../../../go/dsa/union_find/)
