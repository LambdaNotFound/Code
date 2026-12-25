# DSA templates

One folder per LeetCode tag, the same 34 as [go/dsa](../../go/dsa/). Each folder turns the repo's solutions for that tag into reusable templates in Go, Python and Rust, with a README on when to use each variant, its cost, its pitfalls, and which repo problems it solves.

## Index

| Tag | Templates |
|---|---|
| [array](array/) | merge intervals, intersect lists, sweep line, cyclic sort, rotate by reversal |
| [backtracking](backtracking/) | subsets and combinations, permutations, target sum, grid path, constraint placement |
| [bfs](bfs/) | grid by level, multi-source, implicit state graph, bidirectional |
| [binary_search](binary_search/) | lower bound, search on the answer, rotated search, rotated minimum |
| [binary_tree](binary_tree/) | bottom-up with a global, top-down state, level order, in-order iterator, LCA, build from traversals |
| [bit_manipulation](bit_manipulation/) | clear the lowest set bit, DP on bits, XOR cancellation, reverse bits, add without `+` |
| [bitmask](bitmask/) | path over a subset (TSP), fill k groups, split into two sets |
| [bst](bst/) | validate, guided walk, insert, delete, build balanced |
| [counting](counting/) | majority vote, n/k majority, bucket by frequency |
| [design](design/) | LRU cache, O(1) random pick, time-versioned map |
| [dfs](dfs/) | count regions, measure regions, graph components |
| [divide_and_conquer](divide_and_conquer/) | merge sort, quicksort, quickselect |
| [dp](dp/) | **deep dive**: the method, top-down vs bottom-up, space optimization, and one file per family (linear, knapsack, two sequences, grid, interval, state machine, tree, digit) |
| [graph](graph/) | edge list to adjacency, two-colouring, deep copy |
| [greedy](greedy/) | farthest reach, levels without a queue, running balance, earliest end first, undo with a heap |
| [hash_table](hash_table/) | complement lookup, canonical key, run starts, fixed-alphabet count |
| [heap](heap/) | typed heap, top k, k-way merge, two heaps |
| [linked_list](linked_list/) | reverse, middle, cycle start, gap of n, dummy head and merge |
| [math](math/) | fast power, modular power, GCD and LCM, sieve |
| [matrix](matrix/) | spiral, rotate, in-place markers, staircase search |
| [memoization](memoization/) | generic memo, dense 1-D state, index over a string, 2-D state |
| [mono_queue](mono_queue/) | fixed-window max, window max and min, deque over prefix sums |
| [mono_stack](mono_stack/) | next greater or smaller, largest rectangle, trapping water, greedy removal |
| [ordered_set](ordered_set/) | sorted multiset, window ceiling query, window extremes, interval booking |
| [prefix_sum](prefix_sum/) | 1-D and 2-D range sums, count by partner prefix, longest by first index, prefix × suffix, difference array |
| [shortest_path](shortest_path/) | Dijkstra, minimax path, Bellman-Ford with ≤ k edges, 0-1 BFS |
| [simulation](simulation/) | buffered reader, in-place automaton, direction vectors |
| [sliding_window](sliding_window/) | longest valid window, shortest valid window, cover a multiset, fixed size |
| [stack](stack/) | matching pairs, postfix evaluation, infix calculator, save the outer context |
| [string](string/) | expand around centre, skip-one palindrome, digit arithmetic, parse and clamp, read/write pointers, concatenation order |
| [topological_sort](topological_sort/) | Kahn's algorithm, DFS with three colours, leaf trimming, alien dictionary |
| [trie](trie/) | prefix tree, wildcard search, trie with grid DFS, binary trie for XOR |
| [two_pointers](two_pointers/) | opposite ends, fix one then pair, read/write compaction, three-way partition, two sequences |
| [union_find](union_find/) | array DSU, keyed DSU, tree check, cycle edge, weighted DSU |

## Layout

Each folder holds `README.md`, `template.go`, `template_test.go`, `template.py`, `template.rs` and an empty `__init__.py`. `dp/` adds one file per family in each language (`linear.go`, `linear.py`, `linear.rs`, …).

This folder is its own project in each language, separate from `go/`, `python/` and `rust/`:

- **Go:** module `dsatemplates` (`go.mod`). A folder's package is its name without underscores (`package twopointers`). Examples are `Example*` functions with `// Output:` comments, so `go test` checks them.
- **Python:** doctests, run by `pytest` through `pytest.ini`. Every folder has an `__init__.py` so `math/` and `string/` don't shadow the standard library. Where recursion depth grows with the input and could pass Python's limit of about 1000 frames, the template uses an explicit stack (`topo_sort_dfs`, `rob_tree`).
- **Rust:** crate `dsa_templates` (`Cargo.toml`, committed `Cargo.lock`). `lib.rs` is generated: one `#[path = "<tag>/template.rs"] pub mod <tag>;` per folder. Templates are free `pub fn`s with a `#[cfg(test)] mod tests` in the same file. They build on Rust 1.85, the `rust-version` in `Cargo.toml`, so they avoid let-chains and newer std APIs; clippy reads that version and won't suggest them.

A `SLOT:` comment marks each line that changes from problem to problem; the rest is the reusable skeleton.

## Running the checks

```bash
cd notes/dsa_templates
./check.sh
```

`check.sh` regenerates `lib.rs`, then runs `gofmt -l`, `go vet ./...`, `go test ./...`, `pytest`, `check_repo_problems.py` (every number in a README's "Repo problems" column has a row in the [root README](../../README.md), and every solution it cites still matches its fingerprint in `sources.lock`; write "(none in the repo)" for a pattern the repo doesn't use), `cargo test`, `cargo clippy --all-targets -- -D warnings` and `rustfmt --check`, and exits non-zero if any fails. Run `pytest` itself, not `python -m pytest`: the latter puts this folder on `sys.path`, where `math/` and `string/` shadow the standard library. Any other `python` started here does the same, so run a script with `python3 -I`. CI's `templates` job in [build.yml](../../.github/workflows/build.yml) runs `check.sh` on Go 1.23 and Python 3.10, then tests the crate on Rust 1.85.

A template generalizes its solutions, so no check can compare the two; `sources.lock` instead makes a change to a cited solution fail CI until someone rereads the templates that cite it. A cited solution runs from its root README anchor to the next anchor in its file, and its fingerprint ignores comments, docstrings and formatting, but not Python indentation. When the check names a changed solution, reread the templates it lists, fix any that no longer fit, run `python3 -I check_repo_problems.py --update`, and commit `sources.lock` with the change. Adding or removing a citation also needs `--update`.

To add a tag folder, create the five files above and run `./check.sh`; it adds the folder to `lib.rs`.
