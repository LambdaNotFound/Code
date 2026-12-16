# Binary tree

Almost every tree problem is one recursion: **what does a node need from its children (bottom-up), or what does it need from its parent (top-down)?** Settle that first and the code follows.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Bottom-up + global | `MaxPathSum` · `max_path_sum` | return what the parent can extend; record what bends here | 124, 543, 110, 1145 |
| Top-down state | `PathSum` · `path_sum` | pass sums, bounds or paths down as arguments | 113, 1026 |
| Level order | `LevelOrder` · `level_order` | one round per level | 102, 103, 199, 958, 863 |
| In-order iterator | `Inorder` · `inorder` · `Inorder` | stack the left spine; pop, visit, go right | 94, 144, 145, 230 |
| LCA | `LowestCommonAncestor` · `lowest_common_ancestor` | return a found node upward; the first node with both | 236, 1026 |
| Build from traversals | `BuildTree` · `build_tree` | preorder gives the root, inorder splits it | 105 |

**Bottom-up or top-down?** If the answer at a node depends on its subtrees (height, sum, "is balanced"), go bottom-up and return it. If it depends on the path from the root (running sum, ancestor min/max), go top-down and pass it in. When the answer can bend through a node but the parent can only extend one branch, return one value and keep the answer in a variable outside the recursion.

**Cost:** O(n) time. Space is O(h) for recursion: O(log n) when balanced, O(n) when skewed.

**Pitfalls**
- Python: recursion depth equals the tree height, so a 10⁴-node skewed tree overflows the ~1000-frame default. Use the iterative shapes or `sys.setrecursionlimit`.
- Rust: `node.borrow()` returns a guard, so drop it before calling `borrow_mut()` on the same node. Clone an `Rc` to keep a child; that copies a pointer, not the subtree. Compare nodes by identity with `Rc::ptr_eq`, not `==`, which compares whole subtrees.
- Go: `Inorder` returns an `iter.Seq[int]` (Go 1.23), so `for v := range Inorder(root)` can `break` early.
- Python's `max_path_sum` starts `best` at `-inf`, because an all-negative tree has a negative answer.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/binary_tree](../../../go/dsa/binary_tree/)
