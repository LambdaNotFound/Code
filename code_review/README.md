# Code review notes

Notes from the `coding-interviewer` agent ([definition](../.claude/agents/coding-interviewer.md)) on how the Go and Python solutions are built: structure, state, names and copied code. The reviewer writes the notes. You write the code.

## How it works

1. Pick a file from the newest review, starting at the top. Each open box is one thing to change.
2. Fix it your own way. A note says what the reader loses, not what to type.
3. If you disagree, write a line starting `Reply:` under the note.
4. Ask for a re-review: "re-review `codesignal_file_system.go`". The reviewer reads the code as it is now, runs its tests, and ticks the box or says what is left.

Only the reviewer ticks boxes, and nothing here is deleted, so the file shows how each fix went.

Line numbers are from the day of the review and move once you edit. Look for the function's name.

Changing a solution can also break two checks: the root README's line links (`python3 scripts/check_readme_links.py`) and, for code the templates cite, `notes/dsa_templates/sources.lock`. The root `CLAUDE.md` explains both.

## Reviews

| Date | Notes | What it covers |
|---|---|---|
| 12-29-2026 | [2026-12-29-go-python.md](2026-12-29-go-python.md) | Your own functions in `go/dsa`, `go/interview`, `python/interview` and `python/dsa` |
