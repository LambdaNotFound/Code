# spaced_repetition/

Python, stdlib-only, independent of the Go module. Read [README.md](README.md) first — it documents the daily GitHub Actions flow, the SM-2-style scheduling algorithm, and the `sr.py` CLI in full; this file only orients an agent among the files.

- `sr.py` — the scheduler: builds the daily plan, logs solves, computes review dates. Entry point for all commands (`today`, `log`, `undo`, `stats`, `due`, `status`, `resume`, `handle`, which `log-solve.yml` runs for each comment, and `sweep`, the daily workflow's check for comments whose run never finished), and home of `parse_comment`, the comment parser. Tests: `python3 spaced_repetition/test_sr.py`.
- `problems.json` — the fixed 165-problem set (Grind 75 ∪ Grind 169 ∪ Blind 75, deduplicated, bit-manipulation excluded): id, title, slug, difficulty, tags, category, URLs.
- `state.json` — generated, not hand-edited except via the `config` block (tuning knobs) — everything else (review cards, solve log, served plans) is written by `sr.py`. Two GitHub Actions workflows (`.github/workflows/daily-leetcode.yml`, `log-solve.yml`) also commit changes to this file directly to `main`, so `git pull` before editing it locally and `git push` after, per the root CLAUDE.md.

Four things that have caught edits to `sr.py`:

- **Stored config wins.** `load_state` merges `{**DEFAULT_CONFIG, **state["config"]}` and `save_state` writes the merged result back, so the real `state.json` stores every key. A new key in `DEFAULT_CONFIG` reaches it on the next save, but changing an existing default does nothing to the live schedule: edit the `config` block in `state.json` for that. In a test, set config keys before the first save (before logging), or the stored value overrides them.
- **Which commands write.** `today` (it records `served` and deferrals, or the pause), `log`, `undo`, `resume`, `handle` and `sweep` save `state.json`; `status`, `stats` and `due` only read it. There is no `--state` flag, so experiment on a copy of this directory.
- **A served plan can grow.** `today` records `carried`, the items shown on an earlier day and not logged since. When `handle` logs one of them on the plan's own day, `top_up` adds picks for the budget it gives back to that day's plan; additions go at the end, and nothing already in the plan is removed. The page reads `served`, so its `Plan` type lists `carried`.
- **Log entries carry `prev`.** Each entry `log_solve` appends keeps the card and deferral as they were before it. `undo`, and a second log of a problem on the same day, restore from it; a log can't be worked backwards from the card. Entries logged before 11-25-2026 have none and can't be undone. An entry logged with a note also has `note`, which `last_note` puts in the plan of the problem's next review. `state["events"]` records the comments `handle` applied, so none counts twice.

Three contracts outside `sr.py`:

- **Comments log in a strict format.** `20 good` or `#54 hard (needed a hint)`, one per line or comma, plus `undo 54` and `resume`. `parse_comment` reports anything else instead of guessing, because a wrong grade silently moves a review date. Only a note in parentheses may hold commas or words like "slow".
- **The Daily Practice page** reads `state.json`, `problems.json` and the root README from `main`, so renaming a JSON field or changing a plan's shape in `served` breaks it. It finds the day's issue by its exact title (`findDailyIssue`), shows a problem's latest `note` (`lastNote`), and logs plain `<id> <grade>` lines, which `parse_comment` must keep accepting. It calls this repo `LambdaNotFound/GoCode`; the clone's remote is `LambdaNotFound/Code`, and both names work.
- **Workflow edits** must keep the write loop that `daily-leetcode.yml` and `log-solve.yml` share: fetch the newest `main`, apply, commit, push, and start over on a refused push, stopping when a retry finds its own commit already on `main`. `log-solve.yml` has no concurrency group on purpose: one cancelled waiting runs and lost logs. Neither workflow has tests, so run each step's `run:` script with `bash -e` against a throwaway bare repo as `origin` with `gh` stubbed, including a refused push and a push that lands but reports failure.

Root CLAUDE.md has the trigger for when to run `sr.py log` from a Claude session ("solved 200 good" style requests) — don't relitigate that here.
