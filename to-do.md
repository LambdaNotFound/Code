# To-do

Open work in this repo, kept by hand. Last updated 12-13-2026.

## Translate `go/dsa` into Python and Rust

Each folder takes two steps, one commit each:

1. **Go pass.** Fix bugs, correct comments and complexity notes, fill test gaps, and `gofmt` the folder.
2. **Translate.** Put the Python and Rust versions in the same folder and file names as the Go ones. Their tests carry Go's cases plus edge cases. Link every README row's Python and Rust source, anchored at the problem's header comment.

Checks before committing: `go test -race ./...`; `pytest` on Python 3.10 and 3.12, plus each new test file run alone; `cargo test --all-targets --locked`, `cargo clippy --all-targets --locked -- -D warnings`, and `rustfmt --check --edition 2024 dsa/lib.rs`.

"Rows" counts README rows whose Go source is in the folder. The Python and Rust columns count how many of those rows link a solution in that language.

| Done | Folder | Go files | Rows | Python | Rust |
|---|---|---|---|---|---|
| [x] | `array` | 4 | 14 | 14 | 14 |
| [x] | `backtracking` | 6 | 16 | 16 | 16 |
| [x] | `bfs` | 10 | 11 | 11 | 11 |
| [x] | `binary_search` | 5 | 13 | 13 | 13 |
| [x] | `binary_tree` | 8 | 24 | 24 | 24 |
| [x] | `bst` | 3 | 6 | 6 | 6 |
| [x] | `bit_manipulation` | 1 | 5 | 5 | 5 |
| [x] | `bitmask` | 1 | 0 | 0 | 0 |
| [x] | `counting` | 1 | 1 | 1 | 1 |
| [x] | `design` | 18 | 19 | 19 | 19 |
| [x] | `dfs` | 4 | 6 | 6 | 6 |
| [x] | `divide_and_conquer` | 4 | 3 | 3 | 3 |
| [x] | `dp` | 18 | 29 | 29 | 29 |
| [x] | `graph` | 1 | 1 | 1 | 0 |
| [x] | `greedy` | 2 | 6 | 6 | 6 |
| [x] | `hash_table` | 5 | 8 | 8 | 8 |
| [x] | `heap` | 11 | 11 | 11 | 11 |
| [x] | `linked_list` | 4 | 15 | 15 | 13 |
| [x] | `math` | 2 | 3 | 3 | 3 |
| [x] | `matrix` | 2 | 4 | 4 | 4 |
| [x] | `memoization` | 1 | 1 | 1 | 1 |
| [x] | `mono_queue` | 1 | 2 | 2 | 2 |
| [x] | `mono_stack` | 1 | 4 | 4 | 4 |
| [x] | `ordered_set` | 1 | 1 | 1 | 1 |
| [x] | `prefix_sum` | 3 | 7 | 7 | 7 |
| [x] | `shortest_path` | 4 | 8 | 8 | 8 |
| [x] | `simulation` | 1 | 2 | 2 | 2 |
| [x] | `sliding_window` | 3 | 11 | 11 | 11 |
| [x] | `stack` | 4 | 13 | 12 | 12 |
| [x] | `string` | 2 | 14 | 14 | 14 |
| [x] | `topological_sort` | 4 | 5 | 5 | 5 |
| [ ] | `trie` | 4 | 5 | 0 | 0 |
| [ ] | `two_pointers` | 4 | 13 | 0 | 0 |
| [ ] | `union_find` | 4 | 5 | 0 | 0 |

`bitmask` holds TSP, which is not a LeetCode problem, so it has no README row. Two Go rows sit outside `go/dsa/`: 631 Design Excel Sum Formula (`go/design/lld/excel.go`), still Go only, and 407 Trapping Rain Water II (`go/interview/otterai_trap_rain_water.go`), translated 12-12-2026 into `python/interview/` and `rust/interview/`.

## Problems with no Rust version on LeetCode

Decided 12-06-2026: a problem LeetCode offers no Rust template for gets no Rust solution, and its README Rust cell stays empty. These were checked against LeetCode's own language lists on 12-06-2026, for the 263 problems the README links, plus 252, 253 and 759:

- 133 Clone Graph (`graph/graph.go`)
- 138 Copy List with Random Pointer (`linked_list/linked_list.go`)
- 141 Linked List Cycle (`linked_list/linked_list.go`)
- 2625 Flatten Deeply Nested Array (`stack/flatten_deeply_nested_array.go`): LeetCode offers only JavaScript and TypeScript, so no Python either

### Premium problems, not checked

LeetCode hides a premium problem's languages from a logged-out request. To check one, log in, open it, and look at the language menu. The fourteen marked "has Rust" already have a Rust solution here, written before the check.

- [ ] 157 Read N Characters Given Read4
- [ ] 158 Read N Characters Given read4 II - Call Multiple Times
- [ ] 163 Missing Ranges (has Rust)
- [ ] 244 Shortest Word Distance II (has Rust)
- [ ] 252 Meeting Rooms
- [ ] 253 Meeting Rooms II
- [ ] 261 Graph Valid Tree
- [ ] 269 Alien Dictionary
- [ ] 271 Encode and Decode Strings (has Rust)
- [ ] 285 Inorder Successor in BST (has Rust)
- [ ] 311 Sparse Matrix Multiplication
- [ ] 323 Number of Connected Components in an Undirected Graph
- [ ] 339 Nested List Weight Sum (has Rust)
- [ ] 340 Longest Substring with At Most K Distinct Characters
- [ ] 362 Design Hit Counter (has Rust)
- [ ] 408 Valid Word Abbreviation
- [ ] 465 Optimal Account Balancing (has Rust)
- [ ] 499 The Maze III
- [ ] 505 The Maze II
- [ ] 588 Design In-Memory File System (has Rust)
- [ ] 631 Design Excel Sum Formula
- [ ] 716 Max Stack (has Rust)
- [ ] 759 Employee Free Time
- [ ] 772 Basic Calculator III
- [ ] 1087 Brace Expansion (has Rust)
- [ ] 1152 Analyze User Website Visit Pattern (has Rust)
- [ ] 1197 Minimum Knight Moves (has Rust)
- [ ] 1216 Valid Palindrome III
- [ ] 1229 Meeting Scheduler (has Rust)
- [ ] 1429 First Unique Number (has Rust)
- [ ] 1570 Dot Product of Two Sparse Vectors

## Known issues

- [x] `python/dsa/dp/lcs.py` was a 4-line stub that the README linked as 1143's Python solution. It now translates all of `go/dsa/dp/lcs.go` (1143, 718, 1048), 12-06-2026; Rust waits for the `dp` folder.
- [x] 252 Meeting Rooms, 253 Meeting Rooms II and 759 Employee Free Time had no README row, so the practice page showed no "My solution" link for them. Rows added 12-06-2026.
- [x] The Maze problems were numbered the wrong way round: LeetCode's 505 is The Maze II and 499 is The Maze III (confirmed against doocs/leetcode). Fixed in the README and `go/dsa/shortest_path/dijkstra.go` 12-06-2026.
- [ ] The README's tag sections predate the 11-26 folder reorganization. 48, 54 and 73 sit under Array but live in `matrix/`. 102, 103, 199, 863 and 958 sit under Graph (BFS) but live in `binary_tree/`. 105's slicing version sits under Design.
- [ ] There is no local Python 3.10 or newer. `python/CLAUDE.md` says `source venv/bin/activate`, but the clone has no `venv/`, and the system `python3` is 3.9.0, which cannot import the `X | None` annotations.
- [ ] `python/dsa/binary_search/binary_search.py` uses `typing.List`, while newer files use `list[int]`.
- [ ] In `rust/dsa/bst/bst.rs`, `is_valid_bst_deep_tree` passes only because its last call frees the 10,000-node chain one node at a time. Dropping the chain whole overflows a test thread's 2 MiB stack, because `TreeNode`'s drop recurses once per level. `binary_tree/tree_traversal.rs` has a `drop_iteratively` test helper for this.
- [ ] `scripts/sync-claude.sh` defaults to `~/src/GoCode`, not this clone. Run it with `GOCODE_REPO="$PWD"`.
- [ ] The practice page shows only the first README row per problem (`!out.has(slug)` in the Pages repo's `practice/src/lib/practice.ts`), so rows for a second approach never appear.
- [ ] Dead or misfiled Go:
  - `go/dsa/math/rotate_test.go` holds only `package math`.
  - `go/features/basics/enum_test.go` and `time_test.go` have no `Test` functions.
  - `go/interview/unsafe_words.go` imports `gocode/dsa/trie`, which breaks the rule that packages never import one another.
