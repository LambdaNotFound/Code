# CLAUDE.md

Guidance for Claude Code in this repository.

## Commands

Go runs from `go/`, where `go.mod` lives. Python and Rust have their own sections below.

```bash
cd go
go test ./...                                      # all tests
go test ./dsa/backtracking/ -run Test_solveSudoku  # one package, one test
go test ./... -coverprofile=coverage.out && go tool cover -func=coverage.out
```

CI ([`.github/workflows/build.yml`](.github/workflows/build.yml)) checks each project on every push to `main`: Go with `go mod verify`, `build`, `vet` and `test -race`; Rust on stable with `cargo build` and `cargo test`, both `--all-targets --locked`; Python on 3.10 and 3.12 with `compileall`, the full `pytest` run, and each test file alone; `notes/dsa_templates/` with its `check.sh`, Go 1.23, Python 3.10, and Rust both stable and its `rust-version`; `spaced_repetition/test_sr.py` on the runner's own `python3`, as the two bot workflows run `sr.py`; and `scripts/check_readme_links.py` over `README.md`, with its tests. For `go/`, `rust/` and `python/` it runs no formatter or linter, so check that `gofmt -l .` in `go/` lists nothing, and run clippy and rustfmt as the Rust section says. The two bot workflows push with `GITHUB_TOKEN`, so they don't trigger it. Lint workflow edits with `actionlint`.

## Architecture

Code is grouped by language (`go/`, `python/`, `rust/`), then by kind of work:

| Folder | Holds | Go | Python | Rust |
|---|---|---|---|---|
| `dsa/` | algorithm problems, mostly LeetCode, one folder per tag | yes | yes | yes |
| `interview/` | company mock-interview problems, files prefixed by company | yes | yes | yes |
| `design/` | low-level designs and design patterns | yes | not yet | not yet |
| `features/` | the language itself: concurrency, async, fundamentals | yes | not yet | yes |

A language gets one of these folders when it first has code of that kind. `dsa/` is the exception: `python/dsa/` and `rust/dsa/` mirror all 34 of `go/dsa/`'s tag folders plus `types/` and `utils/`, and translate every problem there except where LeetCode offers that language no template. The root holds only what belongs to no single language.

**`go/`** is one Go 1.23 module named `gocode`, so imports read `gocode/dsa/types`.
- `go/dsa/<tag>/`: folders are leetcode.com tags in snake_case, shortened to `bfs`, `dfs`, `bst`, `dp`, `heap`, `mono_stack` and `mono_queue`; a package is its folder name without underscores (`package binarytree`). Beside them sit `types/` (`ListNode`, `TreeNode`, `Interval`, and `Node`, shared by graph, doubly linked and random-pointer problems), `utils/` (test-only helpers for lists, trees, graphs and matrices) and `containers/` (reference data structures; no solution imports them).
- `go/interview/`: its `testdata/file.txt` is read relative to the package directory `go test` runs in.
- `go/design/lld/` and `go/design/patterns/`. [The patterns README](go/design/patterns/README.md) lists the GoF patterns done; the `affirm_*` and `brex_*` files there are company OO problems, not patterns. In `lld/`, `parking_lot.go` and `excel.go` are unfinished stubs and `elevator.go` serves requests in arrival order; their tests pass anyway, so coverage says little there.
- `go/features/concurrency/` and `go/features/basics/`. The channel, mutex, fan-out and `select` patterns are `Example*` functions in `*_example_test.go` files; `go test` runs only those with an `// Output:` comment, so give each one, with output that can't vary.

**Root folders:** `spaced_repetition/` (below), `system_design/` (written design notes), `agent-team-workspace/` (the PR loop's protocol, contract and run state, the definition validators `validate-definitions.py` and `validate-skills.py`, and `research/`), `notes/project_rules/` (interview-practice session prompts), `notes/interview_prep/` (interview prep plans), `notes/dsa_templates/` (below), `scripts/` (`sync-claude.sh` copies `.claude/` into `~/.claude/`, tested by `test-sync-claude.sh`; `check_readme_links.py` checks the root README's table, tested by `test_check_readme_links.py`), `diagrams/` (one Excalidraw diagram whose spec no longer builds here), `to-do.md` (open work, kept by hand) and `dsa-mind-map.md` (the root README's problems as Mermaid mind maps by technique; add each new problem to it). `.cursorrules` is Cursor's copy of the LeetCode conventions below.

### Which tag folder a solution goes in

[agent-team-workspace/research/dsa-by-leetcode-tag/](agent-team-workspace/research/dsa-by-leetcode-tag/proposal.md) has the analysis behind this, and its `mapping.tsv` records where every solution went and why.
- The folder is the leetcode.com tag that names the algorithm the code uses, even when LeetCode doesn't list that tag for the problem: 437 is in `prefix_sum`, 778 and 1631 in `shortest_path`.
- Tree problems go in `binary_tree` or `bst`, even when solved by BFS or DFS; `bfs` and `dfs` hold graph and grid problems.
- Groupings with no tag of their own go in the plain tag: knapsack in `dp`, multi-source and bidirectional BFS in `bfs`, Dijkstra and Bellman-Ford in `shortest_path`. So do solutions that aren't LeetCode problems: QuickSelect in `divide_and_conquer`, TSP in `bitmask`, rod cutting in `dp`, `bst/bst_core.go` in `bst`.
- A file holding several solutions to one problem goes where its first solution goes: `dfs/number_of_islands.go` also holds the BFS and union-find versions. A second folder keeps no exact copy of a solution; a different approach stays in its own algorithm's folder, with its own README row. Adding a solution never moves an existing one, and every tag gets a folder, even for one file.
- Python and Rust use the Go solution's folder and file name, with `.py` or `.rs` for `.go`, even when their approach differs. When Go has the problem in two files, one per approach, a translation goes beside the approach it uses. With no Go solution, the rules above pick the folder.
- File names are lowercase snake_case and never start with a digit, so one name works as a Go file, a Python module and a Rust module. This volume is case-insensitive: a rename that only changes case takes two `git mv` steps.

### Go conventions

- Packages that use `types` dot-import it: `. "gocode/dsa/types"`.
- Tests use `github.com/stretchr/testify/assert`, sit beside the code in the same package, and build inputs with `go/dsa/utils/`. `go/features/basics/` and the GoF files in `go/design/patterns/` instead keep code and tests together in one `_test.go` file. Time a large-input test under `-race`, as CI runs it: race instrumentation once slowed an O(n²) test from 0.9 s to 58 s. Check concurrent code with `-race` too: `booking.go`'s test passes with the lock removed unless it is on.
- Packages never import one another's solutions. A helper that several folders need is copied into each, with a comment naming the original (as at the end of `bst/bst_core.go`).
- Alternatives are suffixed: `Claude` for a different approach (`topKFrequentClaude`), `Naive` for a brute-force baseline, the approach's name for a second solution (`findCheapestPriceBellmanFord`), or `Alt` when both use the same approach (`minTransfersAlt`). LeetCode's own name stays on the main solution, never on the brute force.

## LeetCode conventions

- Follow the given signature exactly; don't change parameters or return types.
- Assume the constraints hold; add no validation the problem doesn't ask for.
- Prefer speed over memory unless the problem limits space.
- Add helpers only when needed; keep solutions self-contained.
- Think through edge cases and time and space complexity before writing code.

**Block comments:** comment out several lines with a GoLand-style `/** ... */` block, every line prefixed by `* `, not `//` per line:
```go
/**
 * s = "abba"
 * Trace:
 * i=1: "a" matches, dp[1]=true
 */
```

## Commit messages

Subjects are `MM-DD-YYYY: <short description>`, dated locally (`date +%m-%d-%Y`), at most 72 characters; the body and trailers go below a blank line. `.githooks/commit-msg` enforces this once a clone runs `git config core.hooksPath .githooks`: it rejects impossible dates and long subjects, and lets git's own merge, revert and fixup subjects through. Run `bash .githooks/test-commit-msg.sh` after changing it. `.githooks/post-commit` then pushes the branch to its remote upstream, never forcing, and says why when the push fails; `git config hooks.autoPush false` turns it off, and `bash .githooks/test-post-commit.sh` tests it. The two GitHub workflows commit in the same format with the Pacific date (`Record daily LeetCode plan`, `Keep daily LeetCode plan paused`, `Log missed LeetCode solves`, `Log LeetCode solves from issue #N`). No hook checks those, so keep the format when editing a workflow.

## Root README (`README.md`)

A hand-kept table of every solved problem, Problem Tag | Problem Name | LeetCode Link | Go Source | Python Source | Rust Source, with each source linked to a line. Add a row with each new solution, in the section for its folder: `SECTIONS` in `scripts/check_readme_links.py` names each `dsa/` folder's section after its leetcode.com tag (`bfs/` is Breadth-First Search), and a subgroup may follow in brackets (`Shortest Path (Dijkstra)`). A new folder needs an entry there. Sections run alphabetically and rows by problem number.
- The Daily Practice page reads this file from `main` (`parseSolutions` in the Pages repo's `practice/src/lib/practice.ts`): the cell linking to `/problems/<slug>` comes before the source cells, and source links stay relative to the repo root. It keeps only a problem's first row, so another folder's approach to the same problem never shows there: put the main solution's row first, and an `_alt` file's row right after it.
- The page's "Show code" panel shows the comment holding the `#L` line and the code after it. Once code has started, the snippet ends at the next block comment or docstring at that comment's indentation, a `// N. Title` line, or a less-indented line (`practice/src/lib/snippet.ts`). So anchor on the problem's header comment, and write notes before alternatives as `//` or `#` comments, since a `/** */` there ends the snippet. A helper after `impl Solution` (Rust) or after the class (Python) never shows. A link to line 1 shows the whole file.
- Anchors move when lines above a solution change; fix them in the same change. `python3 scripts/check_readme_links.py` checks every row: six cells, the LeetCode cell, each link in its own language's column, the file, a line within three of the problem's number, and the section, which must match the links' folder and not be split. To find a line again, take its text from `git show HEAD:<old path>` and search the new file.
- Every row has exactly six cells, even when empty (`|  |`). A stray `||` shifts a link into the next language's column.

## Python sub-project

`python/` is independent of the Go module; run `pytest` from `python/`. [python/CLAUDE.md](python/CLAUDE.md) covers setup and conventions, and explains why imports are package-style (`from dsa.types import TreeNode`) and why nothing may put a `dsa/` folder on `sys.path`. `python/dsa/types/` and `python/dsa/utils/` hold the node classes and test helpers. Python stops recursing near 1000 calls: where LeetCode's input can recurse deeper, the main solution is iterative, and a recursive alternative says so and is tested at 300 deep.

## Rust sub-project

`rust/` is one Cargo package (`tokio_hello_world`, edition 2024) with a committed `Cargo.lock`. `cargo test` runs the Tokio tests in `src/tests.rs`, which fast-forward simulated time with `start_paused`, and the unit tests under `dsa/`.
- `rust/dsa/` is the library target, rooted at `dsa/lib.rs`. A new file needs a `pub mod <file>;` line in its folder's `mod.rs`, or Cargo won't compile it.
- `rust/interview/` sits outside `dsa/` but compiles into the same library, through a `#[path = "../interview/mod.rs"]` module in `dsa/lib.rs`, so it is `crate::interview`.
- Each file defines its own `pub struct Solution;` with LeetCode's signature as an associated function; a class-style problem defines LeetCode's class instead (`LRUCache`, `Trie`, `MedianFinder`), and code that solves no LeetCode problem has its own API (`tsp.rs`'s free functions, `bst_core.rs`'s `Bst`). Each file keeps its tests in a `#[cfg(test)] mod tests` in the same file. An API LeetCode supplies (278's `isBadVersion`, 157's `read4`) becomes a closure parameter, so each test passes its own.
- `dsa/types/` has LeetCode's `ListNode` and `TreeNode` (`crate::types::ListNode`). `dsa/utils/` is test-only: `build_tree`, `parse_tree` (from LeetCode's text, `"[3,9,20,null,null,15,7]"`), `find_node`, `build_list` and `list_to_vec`. Dropping, cloning, comparing or printing a long `Option<Box<ListNode>>` recurses once per node and can overflow a test thread's 2 MiB stack; `list_to_vec` frees a list one node at a time. Deep recursion can overflow it too, so test a recursive solution at LeetCode's deepest input.
- A problem LeetCode offers no Rust template for gets no Rust solution and keeps an empty Rust cell (133, 138, 141 and 2625). Premium problems' language lists weren't checked, and their Rust solutions assume LeetCode's usual signature; `to-do.md` lists them.
- CI runs neither clippy nor rustfmt, so run `cargo clippy --all-targets --locked -- -D warnings` and `rustfmt --check --edition 2024 dsa/lib.rs`. Not `cargo fmt --check`: it also flags older files under `features/`.
- `features/tokio/` and `features/basics/` hold runnable examples, each opening with a `//! Pattern:` line and a `//! Go comparison:` paragraph. Cargo doesn't discover them on its own, so each needs an `[[example]]` block in `Cargo.toml`.

## DSA templates (`notes/dsa_templates/`)

One folder per `go/dsa/` tag, each turning the repo's solutions into reusable templates in Go, Python and Rust, with a README on variants, cost and pitfalls. `dp/` is a deep dive with one file per family. [Its README](notes/dsa_templates/README.md) has the index and conventions.
- It is its own Go module (`dsatemplates`), Cargo crate (`dsa_templates`) and pytest project, independent of `go/`, `python/` and `rust/`. Run `./check.sh` there after any change; CI runs the same script. It regenerates `lib.rs` from the folders, so a new folder needs no manual registration.
- Run plain `pytest`, not `python -m pytest`. Any `python` started in that folder (`-m pytest`, `-m doctest`, a script) puts the folder on `sys.path`, where `math/` and `string/` shadow the standard library, so run a script there with `python3 -I`, as `check.sh` does. Every folder keeps an `__init__.py` for the same reason.
- `SLOT:` comments mark the lines that change per problem. Go examples are `Example*` functions with `// Output:`; Python tests are doctests; Rust tests sit in each file. Rust stays on `Cargo.toml`'s `rust-version` (1.85): no let-chains or newer std APIs. Clippy reads that version and won't suggest them, and CI tests on it.
- A README's "Repo problems" column lists only problems solved in this repo, meaning problems with a root README row, and `sources.lock` holds a fingerprint of each solution it cites, in all three languages. `check.sh` checks both with `check_repo_problems.py`, which cannot tell whether a problem sits in the right variant's row.
- So a change to a cited solution's code in `go/`, `python/` or `rust/` fails CI's templates job; comments, docstrings, formatting and moved anchors don't count, Python indentation does. Reread the templates the failure names and fix any that no longer fit, then run `python3 -I check_repo_problems.py --update` in `notes/dsa_templates/` and commit `sources.lock` with the change. Never run `--update` without rereading them: the lock's diff is the record that someone did.

## Spaced-repetition practice (`spaced_repetition/`)

The daily LeetCode scheduler (stdlib Python, SM-2): `problems.json` is the problem set and `state.json` the review state. [spaced_repetition/README.md](spaced_repetition/README.md) and the folder's `AGENTS.md` have the details.
- When the user reports a solve ("solved 200 good"), run `python3 spaced_repetition/sr.py log <id> <again|hard|good|easy>`, adding `--note "<why>"` if they say what went wrong; the next review's plan shows it. The grade is how the attempt went, not LeetCode's difficulty.
- Two workflows commit `state.json` to `main`: `daily-leetcode.yml` opens each day's "Daily Practice YYYY-MM-DD" issue with the plan, and `log-solve.yml` logs solves from comments on it, or on a "Practice log YYYY-MM-DD" issue. Plans pause after a week with no log, until a solve or a `resume` comment. So `git pull` before touching state, and `git push` after logging locally.
- Only `status`, `stats` and `due` are read-only. `today` records the plan it picks even when its output is thrown away. Experiment on a scratch copy, or run `git checkout -- spaced_repetition/state.json` before committing.
- The Daily Practice page lives in its own repo (`LambdaNotFound/lambdanotfound.github.io`, local clone `/Volumes/Untitled/Workspace/lambdanotfound.github.io`) and has no backend: it reads `state.json`, `problems.json` and `README.md` from `main`. Renaming a JSON field or changing a plan's shape in `served` breaks it, so update `practice/src/lib/practice.ts` in the same piece of work. It finds the day's issue by its exact title (`findDailyIssue`) and logs with plain `<id> <grade>` lines, which `parse_comment` must keep accepting. It calls this repo `LambdaNotFound/GoCode`; this clone's remote is `LambdaNotFound/Code`, and both names work.
- Comments log in a strict format: `20 good` or `#54 hard (needed a hint)`, one per line or comma, plus `undo 54` and `resume`. `parse_comment` reports anything else instead of guessing, because a wrong grade silently moves a review date. Only a note in parentheses may hold commas or words like "slow".
- A workflow edit must keep the write loop both share: fetch the newest `main`, apply, commit, push, and start over on a refused push, stopping when a retry finds its own commit already on `main`. `log-solve.yml` has no concurrency group on purpose: one cancelled waiting runs and lost logs. `state["events"]` keeps retries from logging twice. Neither workflow has tests, so run each step's `run:` script with `bash -e` against a throwaway bare repo as `origin` with `gh` stubbed, including a refused push and a push that lands but reports failure.

## Claude Code configuration

- `.claude/CLAUDE.md` holds the epistemic rules (claim tags, confidence bands, the `[RULES I BROKE]` footer). `system_design/`, `spaced_repetition/` and `notes/project_rules/` each have an `AGENTS.md`; read it before changing anything there.
- `.claude/settings.json` has one `PostToolUse` hook, `.claude/hooks/validate-definitions.sh`. After an edit or `Bash` command that touches an agent, a skill, the PR loop's protocol or contract, `CLAUDE.md`, or the validator, it reruns the definition validator and shows any failures. Run its tests, `.claude/hooks/test-validate-definitions.sh`, after changing the hook or the validator.
- `scripts/sync-claude.sh` installs `.claude/` into `~/.claude/` one unit at a time: a top-level file, an agent file or a skill folder. Run it with `--dry-run` first. It leaves `~/.claude/settings.json` alone unless given `--with-settings`, since it would replace that file whole and the global copy holds machine-local hooks this repo's copy lacks. It prunes only units it installed; a unit kept back with `--exclude` is untracked and left alone from then on.
- Scoping, design, design review, diagrams, concept notes, drills and decks belong to the system-design repo (`/Volumes/Untitled/Workspace/system-design`). Its skills load here too, but they write that repo's layout, so run them there. The PR loop stays here and takes that repo's `requirement.md` or `rfc.md` as its brief. Stock and option analysis lives in the fi repo.
- `.claude/agents/`: `leetcode-reviewer` (reviews Go LeetCode solutions; use it after writing one), `coding-expert` and `coding-bar-raiser` (the PR loop's author and reviewer), `ai-writing-auditor` (prose pass), `architect-reviewer` (one-shot design review), `code-reviewer` (one-shot diff review), `golang-pro` and `rust-pro` (write Go and Rust), `kubernetes-specialist` (read-only on live clusters, guarded by `.claude/agents/hooks/kubectl-guard.sh`) and `multi-agent-coordinator` (plans multi-agent work without running it).
- `.claude/skills/`: `review-code` (Go/Python convention or naming pass over working-tree code), `summarize-changes`, `run-pr-loop` (the PR loop; protocol in [agent-team-workspace/protocols/pr-loop-agent-team-prompt.md](agent-team-workspace/protocols/pr-loop-agent-team-prompt.md), contract in [agent-team-workspace/agent-specs/pr-spec.md](agent-team-workspace/agent-specs/pr-spec.md)), `review-pr` (review a PR, or work through its review comments), `write-rust` (interactive Rust, ownership design first), `check-usage` (Claude API token usage; needs an Admin API key) and `build-agent` (how to create agents, skills and agent loops).
