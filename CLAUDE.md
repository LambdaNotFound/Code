# CLAUDE.md

Guidance for Claude Code in this repository.

## Commands

Go runs from `go/`, where `go.mod` lives. `python/`, `rust/` and `notes/dsa_templates/` are separate projects with sections below.

```bash
cd go
go test ./...                                      # all tests
go test ./dsa/backtracking/ -run Test_solveSudoku  # one package, one test
go test ./... -coverprofile=coverage.out && go tool cover -func=coverage.out
```

CI ([`.github/workflows/build.yml`](.github/workflows/build.yml)) runs on every push to `main`: Go vet and tests with `-race`, Rust, Python 3.10 and 3.12 (the full run, then each test file alone), the DSA templates, `sr.py`'s tests, the interview pad's tests (`ai_coding_practice/`) and the README and mind map checks. It runs no formatter on `go/`, `python/` or `rust/`, and no clippy on `rust/`, so check that `gofmt -l .` in `go/` lists nothing and run the Rust section's two commands. Run `python3 -m unittest` in `ai_coding_practice/` yourself after changing it or the `ai-coding-coach` agent, whose text the pad sends to Claude. The bot workflows' pushes don't trigger it. Lint workflow edits with `actionlint`.

## Architecture

Code is grouped by language (`go/`, `python/`, `rust/`), then by kind of work: `dsa/` (algorithm problems, mostly LeetCode, one folder per tag), `interview/` (company mock-interview problems, files prefixed by company), `design/` (low-level designs and design patterns, Go only) and `features/` (the language itself, Go and Rust). A language gets one of these folders when it first has code of that kind. `dsa/` is the exception: `python/dsa/` and `rust/dsa/` mirror all 34 of `go/dsa/`'s tag folders plus `types/` and `utils/`, and translate every problem there except where LeetCode offers that language no template. The root holds only what belongs to no single language. Root folders should use underscores, never hyphens: `code_review/`, not `code-review/`.

**`go/`** is one Go 1.23 module named `gocode`, so imports read `gocode/dsa/types`.
- `go/dsa/<tag>/`: folders are leetcode.com tags in snake_case, shortened to `bfs`, `dfs`, `bst`, `dp`, `heap`, `mono_stack` and `mono_queue`; a package is its folder name without underscores (`package binarytree`). Beside them sit `types/` (shared node types), `utils/` (test-only helpers) and `containers/` (reference data structures; no solution imports them).
- `go/interview/`: `affirm_spreadsheet.go` reads `testdata/file.txt` by a relative path, which works because `go test` runs in the package folder.
- `go/design/`: the designs in `lld/` are the user's own answers to interview questions, and some are partial; don't finish or rewrite them unasked. In `patterns/`, the `affirm_*` and `brex_*` files are company OO problems, not patterns.
- `go/features/concurrency/`: patterns are `Example*` functions in `*_example_test.go` files. `go test` runs only those with an `// Output:` comment, so give each one, with output that can't vary.

**Other root folders:** `agent_team_workspace/` (the PR loop's files, the definition validators and `research/`), `notes/project_rules/` (interview-practice session prompts; the `coding-coach` agent reads `coding_interview_v1.md`), `notes/interview_prep/` (prep plans and guides; `kubernetes/` is a book, one file per chapter, in the order its `README.md` lists them), `code_review/` (the `coding-interviewer` agent's notes on the user's solutions; the user makes the fixes), `ai_coding_practice/` (mock rounds of AI-assisted coding: a local page, `pad.py`, with its problems and drills; never show the user what a `private/` folder holds before they have done that exercise; `sessions/` is private and git-ignored), `scripts/` and `diagrams/`. `to_do.md` lists open work, kept by hand. `dsa_mind_map.md` maps the root README's problems by technique, plus Hello Interview's unsolved ones, marked ○: add each new problem to it, or delete its ○. `scripts/check_mind_map.py` checks it against the README. The Daily Practice page's Mind Map tab reads it too, so keep its shape. `.cursorrules` is Cursor's copy of the LeetCode conventions below.

### Which tag folder a solution goes in

[The proposal](agent_team_workspace/research/dsa-by-leetcode-tag/proposal.md) has the analysis behind this, and the `mapping.tsv` beside it records where every solution went and why.
- The folder is the leetcode.com tag that names the algorithm the code uses, even when LeetCode doesn't list that tag for the problem: 437 is in `prefix_sum`, 778 and 1631 in `shortest_path`.
- Tree problems go in `binary_tree` or `bst`, even when solved by BFS or DFS; `bfs` and `dfs` hold graph and grid problems.
- Groupings with no tag of their own go in the plain tag: knapsack in `dp`, multi-source and bidirectional BFS in `bfs`, Dijkstra and Bellman-Ford in `shortest_path`. So do solutions that aren't LeetCode problems: QuickSelect in `divide_and_conquer`, TSP in `bitmask`.
- A file holding several solutions to one problem goes where its first solution goes. A second folder keeps no exact copy of a solution; a different approach stays in its own algorithm's folder, with its own README row. Adding a solution never moves an existing one, and every tag gets a folder, even for one file.
- Python and Rust use the Go solution's folder and file name, even when their approach differs. When Go has the problem in two files, one per approach, a translation goes beside the approach it uses. With no Go solution, the rules above pick the folder.
- File names are lowercase snake_case and never start with a digit, so one name works in all three languages. This volume is case-insensitive: a rename that only changes case takes two `git mv` steps.

### Go conventions

- Packages that use `types` dot-import it: `. "gocode/dsa/types"`.
- Tests use `github.com/stretchr/testify/assert`, sit beside the code in the same package, and build inputs with `go/dsa/utils/`. `go/features/basics/` and the GoF files in `go/design/patterns/` instead keep code and tests together in one `_test.go` file.
- Run large-input and concurrency tests with `-race`, as CI does: it once slowed an O(n²) test from 0.9 s to 58 s, and `booking.go`'s test catches a missing lock only with it on.
- Packages never import one another's solutions. A helper that several folders need is copied into each, with a comment naming the original.
- Alternatives are suffixed: `Claude` for a different approach (`topKFrequentClaude`), `Naive` for a brute-force baseline, the approach's name for a second solution (`findCheapestPriceBellmanFord`), or `Alt` when both use the same approach (`minTransfersAlt`). LeetCode's own name stays on the main solution, never on the brute force.

## LeetCode conventions

- Follow the given signature exactly; don't change parameters or return types.
- Assume the constraints hold; add no validation the problem doesn't ask for.
- Prefer speed over memory unless the problem limits space.
- Add helpers only when needed; keep solutions self-contained.
- Think through edge cases and time and space complexity before writing code.
- Comment out several lines with a GoLand-style `/** ... */` block, every line prefixed by `* `, not with `//` per line.

## Commit messages

Subjects are `MM-DD-YYYY: <short description>`, dated locally (`date +%m-%d-%Y`), at most 72 characters; the body and trailers go below a blank line. Once a clone runs `git config core.hooksPath .githooks`, `commit-msg` enforces this and `post-commit` pushes each commit to the upstream branch of the same name, unless `hooks.autoPush` is false. After changing a hook, run its `test-*.sh` in `.githooks/`. The two bot workflows use the same format with the Pacific date, which no hook checks, so keep it when editing one.

## Root README (`README.md`)

A hand-kept table of every solved problem: tag, name, LeetCode link, then Go, Python and Rust sources, each linked to a line. Add a row with each new solution, in the section named for its folder. Sections run alphabetically and rows by problem number. `python3 scripts/check_readme_links.py` checks the cells, links, anchors and sections; a new folder needs an entry in its `SECTIONS`.
- The Daily Practice page reads this table from `main` (`parseSolutions` in the Pages repo's `practice/src/lib/practice.ts`) and keeps only a problem's first row: put the main solution's row first, and an `_alt` file's row right after it.
- The page's "Show code" panel (`practice/src/lib/snippet.ts`) starts at the comment holding the `#L` line. Once code has started, it ends at the next block comment or docstring at that comment's indentation, a `// N. Title` line, or a less-indented line. So anchor on the problem's header comment, and write notes before alternatives as `//` or `#` comments. A helper after `impl Solution` (Rust) or after the class (Python) never shows.
- Anchors move when lines above a solution change; fix them in the same change. To find a line again, take its text from `git show HEAD:<old path>` and search the new file.

## Python sub-project

`python/` is independent of the Go module; run `pytest` from `python/`. [python/CLAUDE.md](python/CLAUDE.md) covers setup and conventions. Imports are package-style (`from dsa.types import TreeNode`), and nothing may put a `dsa/` folder on `sys.path`.

## Rust sub-project

`rust/` is one Cargo package; run `cargo test` from `rust/`. [rust/CLAUDE.md](rust/CLAUDE.md) covers layout and conventions. A new file needs a `pub mod <file>;` line in its folder's `mod.rs`, or Cargo won't compile it. Before committing, run `cargo clippy --all-targets --locked -- -D warnings` and `rustfmt --check --edition 2024 dsa/lib.rs`, since CI runs neither.

## DSA templates (`notes/dsa_templates/`)

One folder per `go/dsa/` tag, turning the repo's solutions into reusable templates in Go, Python and Rust. It is its own Go module, crate and pytest project; [its README](notes/dsa_templates/README.md) has the conventions. Run `./check.sh` there after any change, as CI does.
- `math/` and `string/` there shadow the standard library for any `python` started in that folder: run plain `pytest`, and scripts with `python3 -I`.
- Changing the code of a solution the templates cite, in `go/`, `python/` or `rust/`, fails CI's templates job until `sources.lock` is updated. Reread the templates the failure names and fix any that no longer fit, then run `python3 -I check_repo_problems.py --update` there and commit `sources.lock` with the change. Never run `--update` without rereading them: the lock's diff is the record that someone did.
- A "Repo problems" column lists only problems with a root README row. The check can't tell whether a problem sits in the right variant's row.

## Spaced-repetition practice (`spaced_repetition/`)

The daily LeetCode scheduler (stdlib Python, SM-2). Read its [README.md](spaced_repetition/README.md) and `AGENTS.md` before changing `sr.py`, its JSON files, or the two bot workflows, `daily-leetcode.yml` and `log-solve.yml`.
- When the user reports a solve ("solved 200 good"), run `python3 spaced_repetition/sr.py log <id> <again|hard|good|easy>`, adding `--note "<why>"` if they say what went wrong. The grade is how the attempt went, not LeetCode's difficulty.
- Both workflows commit `state.json` to `main`, so `git pull` before touching state, and `git push` after logging locally.
- Only `status`, `stats` and `due` are read-only. `today` records the plan it picks even when its output is thrown away. Experiment on a scratch copy, or run `git checkout -- spaced_repetition/state.json` before committing.
- The Daily Practice page (its own repo, local clone `/Volumes/Untitled/Workspace/lambdanotfound.github.io`) has no backend: it reads `state.json`, `problems.json`, `README.md`, `dsa_mind_map.md` and the study notes in `notes/interview_prep/` from `main`, finds the day's issue by its exact title, and logs plain `<id> <grade>` lines. Changing any of those breaks it, so update `practice/src/lib/practice.ts`, `mindmap.ts`, `learning.ts` (the notes: its header says which headings and lists it relies on) or `data.ts` (the file paths) there in the same piece of work, then run `npm run test:browser` in its `practice/`, which reads this working tree. After a rename, push this repo first, then that one: the page fails to load the file until both are live.

## Claude Code configuration

- `.claude/CLAUDE.md` holds how to work with the user: answer format, plain English, claim labels, code comment rules and the `[RULES I BROKE]` footer. `spaced_repetition/` and `notes/project_rules/` each have an `AGENTS.md`; read it before changing anything there.
- A `PostToolUse` hook, `.claude/hooks/validate-definitions.sh`, reruns the definition validator after a change to an agent, a skill, the PR loop's protocol or contract, or `CLAUDE.md`. Run `.claude/hooks/test-validate-definitions.sh` after changing the hook or the validator.
- `scripts/sync-claude.sh` installs `.claude/` into `~/.claude/`; its header explains what it replaces and prunes. Run it with `--dry-run` first. `--with-settings` replaces the global `settings.json` whole, losing this machine's own hooks.
- Scoping, design, design review, diagrams, concept notes, concept drills and decks belong to the system-design repo (`/Volumes/Untitled/Workspace/system-design`); run its skills there, since they write that repo's layout. The older notes in `system_design/` moved there on 12-31-2026 in condensed form; the full originals are in this repo's history (`git show 5fab9ad5:system_design/<file>`). The PR loop stays here and takes that repo's `requirements.md` or `rfc.md` as its brief. Stock and option analysis lives in the fi repo.
- `.claude/agents/`: `leetcode-reviewer` (reviews Go LeetCode solutions; use it after writing one), `coding-interviewer` (a FAANG interviewer's view of Go and Python code quality; leaves notes in `code_review/` and re-checks the user's fixes), `ai-coding-coach` (interviewer and coach for AI-assisted coding rounds; run it as the session, `claude --agent ai-coding-coach`), `coding-coach` (the same for the traditional round: mocks, drills and lessons on algorithm problems; `claude --agent coding-coach`; its records go to `coding_practice/`, private and git-ignored), `coding-expert` and `coding-bar-raiser` (the PR loop's author and reviewer), `ai-writing-auditor` (prose), `architect-reviewer` (one-shot design review), `code-reviewer` (one-shot diff review), `golang-pro` and `rust-pro` (write Go and Rust), `kubernetes-specialist` (read-only on live clusters; after changing its guard, run `python3 .claude/agents/hooks/test_kubectl_guard.py`) and `multi-agent-coordinator` (plans multi-agent work without running it).
- `.claude/skills/`: `review-code` (Go/Python convention or naming pass over working-tree code), `summarize-changes`, `run-pr-loop` ([protocol](agent_team_workspace/protocols/pr-loop-agent-team-prompt.md), [contract](agent_team_workspace/agent-specs/pr-spec.md)), `review-pr` (review a PR, or work through its review comments), `write-rust` (interactive Rust, ownership design first), `check-usage` (Claude API token usage; needs an Admin API key) and `build-agent` (how to create agents, skills and agent loops).
