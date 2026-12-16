# To-do

Open work in this repo, kept by hand. Last updated 12-15-2026.

## Translating `go/dsa`: done

All 34 tag folders were reviewed in Go and translated into `python/dsa/` and `rust/dsa/` between 11-26 and 12-14-2026, one commit per step. 279 and 2048, which had only Python solutions, gained Go and Rust on 12-15-2026. The README has 287 rows: 285 with a source in `go/dsa/`, plus 631 Design Excel Sum Formula (`go/design/lld/excel.go`, Go only) and 407 Trapping Rain Water II (`go/interview/otterai_trap_rain_water.go`, translated into `python/interview/` and `rust/interview/`). `bitmask` holds TSP, which is not a LeetCode problem, so it has no row.

Left untranslated on purpose: the problems in the next section; `shortest_path/generic_heap.go`, an adapter for Go's `container/heap`; and the four union-find templates at the top of `union_find/union_find.go`, which solve no LeetCode problem. Every alternative solution Go has is translated, or its Python or Rust file says why not.

- [ ] Decide whether to translate the union-find templates anyway, as TSP, QuickSelect and `bst/bst_core.go` were.

## Problems with no Rust version on LeetCode

Decided 12-06-2026: a problem LeetCode offers no Rust template for gets no Rust solution, and its README Rust cell stays empty. These were checked against LeetCode's own language lists on 12-06-2026, for the 263 problems the README links, plus 252, 253 and 759:

- 133 Clone Graph (`graph/graph.go`)
- 138 Copy List with Random Pointer (`linked_list/linked_list.go`)
- 141 Linked List Cycle (`linked_list/linked_list.go`)
- 2625 Flatten Deeply Nested Array (`stack/flatten_deeply_nested_array.go`): LeetCode offers only JavaScript and TypeScript, so no Python either

### Premium problems, not checked

LeetCode hides a premium problem's languages from a logged-out request. To check one, log in, open it, and look at the language menu. All of these have Python and Rust solutions here except 631, which is Go only; the Rust ones assume LeetCode's usual signature.

- [ ] 157 Read N Characters Given Read4
- [ ] 158 Read N Characters Given read4 II - Call Multiple Times
- [ ] 163 Missing Ranges
- [ ] 244 Shortest Word Distance II
- [ ] 252 Meeting Rooms
- [ ] 253 Meeting Rooms II
- [ ] 261 Graph Valid Tree
- [ ] 269 Alien Dictionary
- [ ] 271 Encode and Decode Strings
- [ ] 285 Inorder Successor in BST
- [ ] 311 Sparse Matrix Multiplication
- [ ] 323 Number of Connected Components in an Undirected Graph
- [ ] 339 Nested List Weight Sum
- [ ] 340 Longest Substring with At Most K Distinct Characters
- [ ] 362 Design Hit Counter
- [ ] 408 Valid Word Abbreviation
- [ ] 465 Optimal Account Balancing
- [ ] 499 The Maze III
- [ ] 505 The Maze II
- [ ] 588 Design In-Memory File System
- [ ] 631 Design Excel Sum Formula
- [ ] 716 Max Stack
- [ ] 759 Employee Free Time
- [ ] 772 Basic Calculator III
- [ ] 1087 Brace Expansion
- [ ] 1152 Analyze User Website Visit Pattern
- [ ] 1197 Minimum Knight Moves
- [ ] 1216 Valid Palindrome III
- [ ] 1229 Meeting Scheduler
- [ ] 1429 First Unique Number
- [ ] 1570 Dot Product of Two Sparse Vectors

## Known issues

- [x] `python/dsa/dp/lcs.py` was a 4-line stub that the README linked as 1143's Python solution. It now translates all of `go/dsa/dp/lcs.go` (1143, 718, 1048), 12-06-2026; Rust waits for the `dp` folder.
- [x] 252 Meeting Rooms, 253 Meeting Rooms II and 759 Employee Free Time had no README row, so the practice page showed no "My solution" link for them. Rows added 12-06-2026.
- [x] The Maze problems were numbered the wrong way round: LeetCode's 505 is The Maze II and 499 is The Maze III (confirmed against doocs/leetcode). Fixed in the README and `go/dsa/shortest_path/dijkstra.go` 12-06-2026.
- [x] The README's tag sections predated the 11-26 folder reorganization. 48, 54 and 73 now sit under a new Matrix section, and 102, 103, 199, 863 and 958 under Tree, 12-15-2026. The rows for 105's and 1293's `_alt` files came before their main rows, so the practice page showed the alternatives; they and 465's now sit right after their main rows.
- [ ] There is no local Python 3.10 or newer. `python/CLAUDE.md` says `source venv/bin/activate`, but the clone has no `venv/`, and the system `python3` is 3.9.0, which cannot import the `X | None` annotations.
- [x] `python/dsa/binary_search/binary_search.py` used `typing.List`; it uses `list[int]` since 12-15-2026.
- [ ] Six more Python files still import `typing.List`: `dsa/array/interval.py`, `dsa/heap/top_k_frequent.py`, `dsa/heap/merge_k_lists.py`, `dsa/dp/lis.py`, `dsa/dp/word_break.py` and `interview/affirm_end_of_day_balance.py`.
- [x] In `rust/dsa/bst/bst.rs`, `is_valid_bst_deep_tree` passed only because its last call freed the 10,000-node chain one node at a time; dropped whole, the chain overflows a test thread's 2 MiB stack. Since 12-15-2026 it frees the chain with its own copy of `drop_iteratively`.
- [ ] `scripts/sync-claude.sh` defaults to `~/src/GoCode`, not this clone. Run it with `GOCODE_REPO="$PWD"`.
- [ ] The practice page shows only the first README row per problem (`!out.has(slug)` in the Pages repo's `practice/src/lib/practice.ts`), so rows for a second approach never appear.
- [x] `go/features/basics/enum_test.go` (a `Color` enum and a card-purchase model guarded by a mutex) and `time_test.go` (layout notes and a `parse_date` helper) held code but no `Test` functions. Both have tests since 12-15-2026; `parse_date` had ignored its argument, and the layout mnemonic's 7 is the zone offset, not the weekday. (`go/dsa/math/rotate_test.go`, an empty stub, was deleted 12-07-2026.)
- [x] 26 Go files failed `gofmt -l`, and CI doesn't check formatting; all were formatted 12-15-2026 (whitespace only, no README anchor moved). Six are in reviewed folders, last changed before `gofmt` joined each folder's Go pass: `array/array_test.go`, `binary_search/binary_search_test.go` and `median_of_two_sorted_arrays_test.go`, and `bst/bst_core.go`, `bst_core_test.go` and `bst_test.go`. The other 20 are in `dsa/containers/`, `design/lld/`, `interview/` and `features/concurrency/`. Formatting can move lines, so check the README anchors after.
