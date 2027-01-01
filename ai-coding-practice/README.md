# AI coding practice

Practice for the coding round where you work in a small codebase with an AI chat beside you.

```bash
cd ai-coding-practice
python3 pad.py        # then open http://127.0.0.1:8790
```

You get 60 minutes, an editor, a Run button, an AI that can answer but not edit, and an interviewer who asks about what you do. Type your side of the conversation, or dictate it. The clock doesn't pause, even if you close the tab. At the end, hidden tests run and the coach grades the session's log.

A **drill** takes one skill from a round, on the same screen: *Read unfamiliar code* (8 minutes) or *Find what makes it slow* (15 minutes). A coach judges each answer at once, and after a miss you get one more try before you see the answer. A drill isn't graded, and nothing is cut off when a question's time has passed. Each has four exercises, and Start picks one you haven't done.

It needs Python 3.9 or later and Claude Code, signed in. The AI and the interviewer both use your Claude login and count toward its usage. Stopping `pad.py` ends the round, but its log and your code stay on disk.

| Path | What it is |
|---|---|
| `pad.py` | The local server: runs your code, asks Claude, writes the log |
| `web/index.html` | The page |
| [../.claude/agents/ai-coding-coach.md](../.claude/agents/ai-coding-coach.md) | The interviewer and coach; the pad uses its text, so change the coaching there |
| `problems/<name>/` | One problem each. **`private/` holds the answers: don't open it before the debrief** |
| `drills/<name>/` | One drill exercise each, with the answers in `private/` |
| `sessions/` | Your logs, code and debriefs, on this machine only; git ignores them |
| `mockup/index.html` | The first mock-up of the page, with scripted replies |

For a drill on another skill, or to talk a session over, use the coach in a terminal: `claude --agent ai-coding-coach`.

## Adding a problem

Copy the shape of an existing one: `problem.json` (instructions and the four parts), `starter/` (what you open), `later/` (what the last part adds) and `private/` (notes for the interviewer, `solution/`, `first_try/` with the plain answer, and `test_hidden.py`). `test_problems.py` checks that the starter fails where it should, the solution passes everything, and the plain answer is too slow for the last part. Use a story, code and data of your own: this repo is public, so nothing copied from a practice site belongs in it.

A drill exercise has `drill.json` (the questions), `starter/` and `private/`: `answers.json` says what a right answer needs and gives one. A reading drill also keeps what `main.py` prints and the change that the last question asks for. A slow-code drill keeps a `solution/` and a `half/`, an idea that fixes only one of the two data files. `test_drills.py` checks all of it.

## Tests

```bash
python3 -m unittest    # about a minute; needs no login
```
