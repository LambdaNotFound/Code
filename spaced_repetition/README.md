# LeetCode Spaced Repetition

Daily practice scheduler for 165 problems (Grind 75 ∪ Grind 169 ∪ Blind 75, deduplicated, bit-manipulation excluded). Counteracts the forgetting curve with an SM-2-style algorithm: each solved problem comes back for review at growing intervals (2d → 5d → ~2w → ~1mo → ...), shrinking when you struggle.

## Daily flow

1. Early each day, Pacific time, a GitHub Actions workflow ([`.github/workflows/daily-leetcode.yml`](../.github/workflows/daily-leetcode.yml)) runs `sr.py today --md` on GitHub's servers and opens a **new issue per day** titled "Daily Practice YYYY-MM-DD" (before 11-25-2026, "Daily LeetCode YYYY-MM-DD") with the plan as its body (previous days' issues stay open until you close them; logging by comment works either way): ~2-3 problems per day — Easy costs 1, Medium/Hard costs 2, against a daily budget of 4. Reviews take up to half the budget (due-order); the other half is reserved for new problems so a heavy review day can't starve them. New problems are introduced by **category rotation**: each problem carries one of 16 Grind-style categories (`category` in problems.json), and the next new problem comes from the category that least recently got one — so every topic gets fresh coverage roughly every 2 weeks, and a full first pass takes ~4-5 months. Problems you have never been shown come before ones you were shown and ignored. The comment @-mentions you, so the GitHub mobile app pushes a notification with clickable links — no laptop needed.
2. Solve them on LeetCode (premium problems link to a free mirror on leetcode.ca).
3. Log each solve, any of four ways:
   - **On the [Daily Practice page](https://lambdanotfound.github.io/practice/)** (source in the `lambdanotfound.github.io` repository): it shows the latest plan from `state.json`, with grade buttons and your own solution's code for each problem. "Log on GitHub" copies your grades and opens the plan's "Daily Practice" issue; paste them as a comment and `log-solve` logs them and replies. With a saved token, "Log now" posts that comment for you. If the page can't find the plan's issue, it opens a new issue titled "Practice log YYYY-MM-DD" with your grades filled in instead; submit it and `log-solve` logs them, replies, and closes the issue. Only comments and issues you write count. An issue that logs nothing stays open, so you can comment a correction on it; it closes once that logs something.
   - **From your phone (no laptop):** comment on the day's "Daily Practice" issue, one problem per line, the number and then the grade: `20 good`, and `54 hard` on the next line (or `20 good, 54 hard` on one). A `#` before the number is fine, and so is a note on what went wrong: `54 hard (needed a hint)`. The note is saved in `state.json` and shown beside the problem in the plan of its next review. Put it in parentheses: outside them, a comma or "and" ends it, and a word that is also a grade ("no", "slow") gets the line reported instead of logged. Notes are public, like the rest of this repository. The [`log-solve` workflow](../.github/workflows/log-solve.yml) logs each line, commits `state.json`, and replies with the next review dates. Only your own comments trigger it. A line it can't read, such as `#53 Maximum Subarray good`, `53, good` or `#9 not good`, is not logged, and the reply says so; write it again as `53 good`. `undo 54` takes back the latest log of #54 and puts its card back exactly as it was. Logging a problem a second time on the same day replaces the first grade, so a redo or a correction doesn't count twice. Comments can come as fast as you like: each run logs on top of whatever another run pushed first, and never applies a comment twice. If a run doesn't finish, the next daily run's missed-log check logs that comment anyway (from three days back, under the date you wrote it) and replies that it was logged late. It doesn't replay `undo`, since a late undo could take back a newer log.
   - Tell Claude in any Cowork chat ("solved 200 good, 33 again").
   - Run it directly:

```bash
python3 sr.py log <id> <again|hard|good|easy> [--note "what went wrong"]
```

Grades describe **how the attempt went**, not the problem's LeetCode difficulty (that's static and already in `problems.json`):

| Grade | Means | Also accepted |
|---|---|---|
| `again` | needed the solution | `failed`, `fail`, `stuck`, `blanked`, `no` |
| `hard` | solved, but slow or messy (the interval still grows, by at least a day) | `slow`, `rough`, `tough` |
| `good` | solved with minor friction | `medium`, `ok`, `okay`, `fine`, `yes` |
| `easy` | quick and clean | `trivial`, `quick`, `clean` |

`medium` maps to `good` because it reads naturally — but it means "moderate friction on this attempt", not "this is a Medium problem".

Unlogged problems carry over to the next day, then get deferred (see below) so the rotation continues — skipping a day pauses the schedule rather than breaking it. Because the plan is made early in the day, those carried-over problems are in it even when you solve them later that day; the plan records them under `carried`, and logging one gives its budget back: `log-solve.yml` tops up today's plan with what it would have picked had you logged first (`top_up` in `sr.py`), updates today's issue, and names the addition in its reply. Logging a problem first shown today adds nothing.

**State sync:** the workflow commits `state.json` to `main` after each run (it records which plan was served). Run `git pull` before logging locally, and `git push` after — GitHub is the source of truth for review state.

**Timing notes:** GitHub cron is UTC-only and scheduled runs are routinely delayed or dropped (about 30 minutes in August 2026; by November, 2-4 of each day's hourly slots ran, hours late), so the workflow fires hourly at :30 and the guard proceeds only when today's issue (by Pacific date) doesn't exist yet. The first attempt that lands on a Pacific day posts its plan and the later crons act as automatic retries. In November 2026 that first run came between midnight and 4 AM PT on 8 days of 9, so the plan is usually waiting by morning; on the ninth it came around 6 PM. From 11-29 to 12-14 it came before 4 AM on 8 days of 16, by 10 AM on 13, and between 3 and 6 PM on the other 3, going by the times of the bot's commits.

**If you don't log:** a problem served `carry_limit` times (default 2, not necessarily on consecutive days) without a grade is assumed skipped and pushed back — 4 days, then 8, 16, up to `defer_max_days` (24) if you keep ignoring it. Deferred items return automatically and nothing is dropped from the deck: a review comes back when its window ends, and a new problem you never logged waits behind the never-seen ones after that. Logging a problem clears its deferral and resets the count. Separately, a review card already shown recently but never graded is sorted to the *back* of the review queue, so it can't keep winning on due-date order and crowding out cards that are genuinely waiting.

**If you take a break:** after `pause_after` days without a log (default 7) plans stop: no issues, no deferrals, nothing piling up. One "Daily Practice paused since YYYY-MM-DD" issue tells you. To come back, press Resume on the page, comment `resume` on any plan issue, log any solve, or run the workflow by hand. That restores every card's real due date and settles the showings you ignored, so your old problems come back first, with one new problem a day mixed in. While paused, `state.json` changes once a month, because GitHub disables scheduled workflows after about 60 days without activity.

**Why the same problems recur:** three legitimate causes before suspecting a bug — (1) a problem graded `again` is deliberately due the very next day; (2) an ungraded problem is re-offered once before being deferred; (3) a large overdue backlog means the oldest cards keep surfacing. Only the third grows without bound, which is why overdue reviews earn extra daily capacity (`backlog_step`, `backlog_bonus_max`). Grading what you're served is what makes the intervals spread out. GitHub auto-disables schedules after ~60 days without repo activity — pushing your solutions counts as activity. You can also trigger a run manually from the Actions tab (workflow_dispatch).

## Commands

```bash
python3 sr.py today     # today's plan (idempotent — same output all day)
python3 sr.py log 1 good
python3 sr.py undo 1    # take back the latest log of #1
python3 sr.py stats     # progress overview
python3 sr.py due       # every card's next review date
python3 sr.py status    # "active" or "paused YYYY-MM-DD"
python3 sr.py resume    # end a pause
```

## Files

- `problems.json` — the 165-problem set: id, title, slug, difficulty, tags, category, source lists, URL, and `paid` (premium entries also carry `alt_url` to leetcode.ca)
- `state.json` — created on first run; review cards, served plans, and full solve log. Delete it to reset all progress.
- `sr.py` — scheduler, stdlib only
- `test_sr.py` — its tests, run against a temporary state file: `python3 spaced_repetition/test_sr.py`

## Tuning

Edit `config` inside `state.json`: `daily_budget` (default 4), `new_budget` (slice reserved for new problems, default 2), `new_per_day` (default 2), `new_order` (`category_rotation` or `curated`), `cost` per difficulty (default E=1, M=2, H=2), `carry_limit` (default 2), `defer_days` (default 4), `defer_max_days` (24), `backlog_step` (5), `backlog_bonus_max` (2), `pause_after` (7; 0 turns pausing off) and `max_hard` (2: at most this many Hard problems a day, reviews and new together; a Hard review over it waits a day, a Hard new problem gives way to the next one).

Pace levers, measured by simulation: budget 4 / new 2 ≈ 2.4 problems/day, ~13-day tag rotation, full pass ~4.5 months, but overdue reviews queue up over time. Raise `daily_budget` to 6-7 (keeping `new_budget` 2) to clear reviews on schedule at ~3.5 problems/day; raise both (e.g. 10/5) to finish the deck in ~2 months at ~5 problems/day. Overdue reviews aren't lost — they serve oldest-first as budget allows. To change the delivery time or switch to every-other-day, edit the cron expressions in the workflow file (remember they're UTC) — intervals are date-based, so nothing else needs to change.

## Note for Claude sessions

When the user reports solving a problem, run `python3 spaced_repetition/sr.py log <id> <grade>` from the repo root, with `--note` when they say what went wrong. Map casual phrasing to grades conservatively ("got it but took forever" → hard). This folder is independent of the Go module — no Go tests apply.
