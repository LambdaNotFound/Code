# AI coding practice

Practice for the coding round where you work in a small codebase with an AI chat beside you.

| Path | What it is |
|---|---|
| [.claude/agents/ai-coding-coach.md](.claude/agents/ai-coding-coach.md) | The interviewer and coach |
| [mockup/index.html](mockup/index.html) | A clickable mock-up of the practice screen; its replies are scripted |
| `sessions/` | Your logs and debriefs, on this machine only; git ignores them |

To talk to the coach in a terminal:

```bash
cd ai-coding-practice
claude --agent ai-coding-coach
```

It has to start in this folder: Claude Code finds an agent in the folder it starts in or one above it.
