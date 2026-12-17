# Graph

Before you pick a traversal, decide what the nodes and edges are. Words become nodes connected by one-letter edits, accounts are joined by shared emails, a grid's cells are joined to their neighbors. This folder holds the modeling steps; the traversals live in their own folders.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Edge list → adjacency | `BuildAdjacency` · `build_adjacency` | `adj[u]` lists u's neighbors; both ways if undirected | (start of most graph problems) |
| Two-coloring | `IsBipartite` · `is_bipartite` | neighbors get opposite colors; a clash is an odd cycle | (none in the repo) |
| Deep copy | `CloneGraph` · `clone_graph` | an original→clone map is both visited set and lookup | 133 (`graph.go`), 138 |

**Choosing the traversal**

| Question | Go to |
|---|---|
| reachable? components? | [dfs](../dfs/) or [union_find](../union_find/) |
| fewest edges | [bfs](../bfs/) |
| cheapest path, weighted | [shortest_path](../shortest_path/) |
| dependency order, cycle in a directed graph | [topological_sort](../topological_sort/) |
| connectivity under added edges | [union_find](../union_find/) |

**Cost:** building is O(V + E). Each traversal is O(V + E) as well.

**Pitfalls**
- An adjacency matrix costs O(V²) memory, so use lists unless V is small or the input already is a matrix (547).
- 133: register the clone in the map **before** visiting its neighbors, or a cycle makes a second clone of the same node.
- Rust: use indices (`Vec<Vec<usize>>`). Pointer graphs need `Rc<RefCell<>>` plus `Weak` to break cycles, and LeetCode has no Rust stub for 133 at all.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/graph](../../../go/dsa/graph/)
