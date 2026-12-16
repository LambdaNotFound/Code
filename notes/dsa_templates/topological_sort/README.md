# Topological sort

Use it for dependencies: an order in which every prerequisite comes first, a check that no order exists (a cycle), or a DP that must visit nodes after all their predecessors (longest path in a DAG, 329).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Kahn's algorithm | `TopoSort` · `topo_sort` | queue of in-degree-0 nodes; fewer than n out means a cycle | 207, 210, 329 |
| DFS, three colours | `TopoSortDFS` · `topo_sort_dfs` | gray = on the path; reversed post-order | 207, 210 |
| Leaf trimming | `FindMinHeightTrees` · `find_min_height_trees` | Kahn on undirected degrees; the last 1–2 nodes are the centre | 310 |
| Build the graph first | `AlienOrder` · `alien_order` | one edge per adjacent word pair, at the first difference | 269 |

**Kahn or DFS?** Kahn is iterative, gives levels for free (1136: semesters = number of BFS layers), and makes "lexicographically smallest order" a matter of swapping the queue for a min-heap. DFS finds the cycle's back edge directly and suits graphs built lazily. In Python, write the DFS iteratively once n can exceed about 1000.

**Cost:** O(V + E) time and space.

**Pitfalls**
- Edge direction: LeetCode's `[a, b]` in 207/210 means b → a.
- Kahn's cycle test is `len(order) < n`; DFS's is reaching a gray node. A black node is a finished one, not a cycle.
- 269: a word followed by its own proper prefix (`"abc"`, `"ab"`) has no valid order. Repeated letter pairs add duplicate edges; count each in in-degree consistently, or keep a set.
- 310 isn't a DAG problem; it borrows Kahn's peeling on an undirected tree.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/topological_sort](../../../go/dsa/topological_sort/)
