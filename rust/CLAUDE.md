# CLAUDE.md

Rust conventions. The root `CLAUDE.md` has the repo-wide rules, including which folder a solution goes in.

`rust/` is one Cargo package (`tokio_hello_world`, edition 2024) with a committed `Cargo.lock`. `cargo test` runs the Tokio tests in `src/tests.rs`, which fast-forward simulated time with `start_paused`, and the unit tests under `dsa/`.

## Layout

- `dsa/` is the library target, rooted at `dsa/lib.rs`. A new file needs a `pub mod <file>;` line in its folder's `mod.rs`, or Cargo won't compile it.
- `interview/` sits outside `dsa/` but compiles into the same library, through a `#[path = "../interview/mod.rs"]` module in `dsa/lib.rs`, so it is `crate::interview`.
- `dsa/types/` has LeetCode's `ListNode` and `TreeNode` (`crate::types::ListNode`). `dsa/utils/` is test-only: `build_tree`, `parse_tree` (from LeetCode's text, `"[3,9,20,null,null,15,7]"`), `find_node`, `build_list` and `list_to_vec`.
- `features/tokio/` and `features/basics/` hold runnable examples, each opening with a `//! Pattern:` line and a `//! Go comparison:` paragraph. Cargo doesn't discover them on its own, so each needs an `[[example]]` block in `Cargo.toml`.

## Solutions

- Each file defines its own `pub struct Solution;` with LeetCode's signature as an associated function, and keeps its tests in a `#[cfg(test)] mod tests` in the same file.
- A class-style problem defines LeetCode's class instead (`LRUCache`, `Trie`, `MedianFinder`). Code that solves no LeetCode problem has its own API (`tsp.rs`'s free functions, `bst_core.rs`'s `Bst`).
- An API LeetCode supplies (278's `isBadVersion`, 157's `read4`) becomes a closure parameter, so each test passes its own.
- A problem LeetCode offers no Rust template for gets no Rust solution and keeps an empty Rust cell in the root README (133, 138, 141 and 2625). Premium problems' language lists weren't checked, and their Rust solutions assume LeetCode's usual signature; `to-do.md` lists them.
- Dropping, cloning, comparing or printing a long `Option<Box<ListNode>>` recurses once per node and can overflow a test thread's 2 MiB stack; `list_to_vec` frees a list one node at a time. Deep recursion can overflow it too, so test a recursive solution at LeetCode's deepest input.

## Checks

CI runs neither clippy nor rustfmt, so run both:

```bash
cargo clippy --all-targets --locked -- -D warnings
rustfmt --check --edition 2024 dsa/lib.rs   # not `cargo fmt --check`: it also flags older files under features/
```
