# To-do

Open work in this repo, kept by hand. Last updated 12-24-2026.

## Translating `go/dsa`: done

All 34 tag folders were reviewed in Go and translated into `python/dsa/` and `rust/dsa/` between 11-26 and 12-14-2026, one commit per step. 279 and 2048, which had only Python solutions, gained Go and Rust on 12-15-2026. 7, 9, 658 and 1730, which the practice deck had but the repo did not, were added in all three languages on 12-21-2026. The README has 291 rows: 289 with a source in `go/dsa/`, plus 631 Design Excel Sum Formula (`go/design/lld/excel.go`, Go only) and 407 Trapping Rain Water II (`go/interview/otterai_trap_rain_water.go`, translated into `python/interview/` and `rust/interview/`). `bitmask` holds TSP, which is not a LeetCode problem, so it has no row.

Left untranslated on purpose: the problems in the next section, and `shortest_path/generic_heap.go`, an adapter for Go's `container/heap`. Every alternative solution Go has is translated, or its Python or Rust file says why not.

- [x] The four union-find templates at the top of `union_find/union_find.go` solve no LeetCode problem, but were translated like TSP, QuickSelect and `bst/bst_core.go`: Python 12-15-2026, Rust 12-16-2026.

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
- [ ] 1730 Shortest Path to Get Food

## Known issues

- [x] `python/dsa/dp/lcs.py` was a 4-line stub that the README linked as 1143's Python solution. It now translates all of `go/dsa/dp/lcs.go` (1143, 718, 1048), 12-06-2026; Rust followed with the `dp` folder.
- [x] 252 Meeting Rooms, 253 Meeting Rooms II and 759 Employee Free Time had no README row, so the practice page showed no "My solution" link for them. Rows added 12-06-2026.
- [x] The Maze problems were numbered the wrong way round: LeetCode's 505 is The Maze II and 499 is The Maze III (confirmed against doocs/leetcode). Fixed in the README and `go/dsa/shortest_path/dijkstra.go` 12-06-2026.
- [x] The README's tag sections predated the 11-26 folder reorganization. 48, 54 and 73 now sit under a new Matrix section, and 102, 103, 199, 863 and 958 under Tree, 12-15-2026. The rows for 105's and 1293's `_alt` files came before their main rows, so the practice page showed the alternatives; they and 465's now sit right after their main rows.
- [ ] There is no local Python 3.10 or newer. `python/CLAUDE.md` says `source venv/bin/activate`, but the clone has no `venv/`, and the system `python3` is 3.9.0, which cannot import the `X | None` annotations.
- [x] `python/dsa/binary_search/binary_search.py` used `typing.List`; it uses `list[int]` since 12-15-2026.
- [x] Six more Python files imported `typing.List`: `dsa/array/interval.py`, `dsa/heap/top_k_frequent.py`, `dsa/heap/merge_k_lists.py`, `dsa/dp/lis.py`, `dsa/dp/word_break.py` and `interview/affirm_end_of_day_balance.py`. They use `list[...]` since 12-16-2026, and no file in `python/` imports `typing.List`.
- [x] In `rust/dsa/bst/bst.rs`, `is_valid_bst_deep_tree` passed only because its last call freed the 10,000-node chain one node at a time; dropped whole, the chain overflows a test thread's 2 MiB stack. Since 12-15-2026 it frees the chain with its own copy of `drop_iteratively`.
- [x] `scripts/sync-claude.sh` defaulted to `~/src/GoCode`, not this clone. Since 12-16-2026 it defaults to the checkout that holds the script, and `test-sync-claude.sh` covers that.
- [ ] The practice page shows only the first README row per problem (`!out.has(slug)` in the Pages repo's `practice/src/lib/practice.ts`), so rows for a second approach never appear.
- [x] `go/features/basics/enum_test.go` (a `Color` enum and a card-purchase model guarded by a mutex) and `time_test.go` (layout notes and a `parse_date` helper) held code but no `Test` functions. Both have tests since 12-15-2026; `parse_date` had ignored its argument, and the layout mnemonic's 7 is the zone offset, not the weekday. (`go/dsa/math/rotate_test.go`, an empty stub, was deleted 12-07-2026.)
- [x] 26 Go files failed `gofmt -l`, which CI doesn't run: six in reviewed folders (array, binary_search, bst), last changed before `gofmt` joined each folder's Go pass, and 20 in `dsa/containers/`, `design/lld/`, `interview/` and `features/concurrency/`. All were formatted 12-15-2026; the diff was whitespace only, and no README anchor moved.
- [x] Eight README rows sat in a section that contradicted their folder while a matching section existed: 31 and 1570 now sit under Two Pointers, 36 under Hash Table, 104 and 543 under Tree, 311 under Matrix, 630 (greedy, not a topological sort) under Greedy and 1429 under Design, 12-16-2026. Each has one row, so the practice page shows the same solution.
- [x] The other README sections that differed from the folders now match them, 12-24-2026. Each `dsa/` folder's section takes its leetcode.com tag name, so Graph (BFS), Graph (DFS), Graph (Topological Sort) and Tree Map became Breadth-First Search, Depth-First Search, Topological Sort and Ordered Set, and Tree split into Binary Tree and Binary Search Tree. Subgroups kept their brackets: Breadth-First Search (Multi-Source) and (Bidirectional), Shortest Path (Dijkstra) and (Bellman-Ford), Dynamic Programming (Knapsack). The plain Graph section's 200, 261, 463, 721 and 815 moved to their folders' sections, 157 and 158 to a new Simulation, 169 to a new Counting, 339 and 341 from Recursion to Depth-First Search, and 53 and 152 out of Knapsack. Only tag cells changed, and every problem's first row stayed the same. `check_readme_links.py` now fails on a section that doesn't match its folder.
- [x] `anyhow` and `tokio-util` were `rust/` dependencies that only the `features/` examples use, which Cargo 1.100's `unused_dependencies` lint reports. They are dev-dependencies since 12-16-2026; `Cargo.lock` is unchanged.
- [x] `spaced_repetition/test_sr.py` ran in no CI job, though `sr.py` runs on GitHub every day. A `Spaced repetition` job in `build.yml` runs it since 12-16-2026.
- [x] The DSA templates' READMEs cited 15 problems the repo doesn't solve in their "Repo problems" columns (35, 40, 204, 260, 372, 451, 452, 695, 698, 701, 785, 886, 912, 1091, 1922), against the rule in CLAUDE.md, and `binary_search/README.md` listed 475 and 1235 under search on the answer, though the repo solves both with an upper-bound search. Fixed 12-16-2026; `check.sh` now runs `check_repo_problems.py`, which fails on a citation with no root README row.
- [x] A pass over all 239 template citations against the repo's own solutions moved those filed under a variant their solution doesn't use: 252 and 759 to merge intervals (both merge), 1197 to bidirectional BFS, 219 to hash-table complement lookup, and dropped 1026 from LCA, 621 from undo-with-a-heap, 61 from gap-of-n, 74 from staircase search, and 229 and 365 from counting's and math's rows. 73, 191, 347 and 5/647 stay, marked with the approach the repo uses instead. 12-16-2026; `check_repo_problems.py` can't catch this kind, so recheck by hand when a README row changes.
- [x] `go/interview` was reviewed 12-21-2026, and the bugs found were fixed with tests: the CodeSignal file server's rollback, overdue payments and merged histories in the banking system, a recipe history that nothing recorded, a nil map in the notification limiter, and smaller ones listed in the commit. `task_management.go` and `track_user_login.go`, commented out whole, are code again.
- [ ] Three `go/interview` files leave a question only the original problem statement can answer: `affirm_user_offer.go` never lists an offer a user hasn't redeemed yet, `graph_coloring.go` treats 0° and 355° as far apart, and `affirm_transaction_counter.go` counts a transaction from exactly 3600 seconds ago while its commented-out alternative doesn't. Two readings were chosen without the statement: `ProgressiveFS.DecompressFile` fails when the owner lacks the capacity, and a merged bank account's past balance is the sum of both.
