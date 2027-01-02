---
description: Run the PR loop — coding-expert turns a requirements/design brief into code on a branch, coding-bar-raiser reviews and challenges it for up to 4 rounds, ai-writing-auditor audits the PR description, ending in a high-quality PR ready for human review. Use when the user asks to run the PR loop, wants a design or requirements implemented as a reviewed PR, or wants to resume an interrupted PR loop by slug. Not for quick edits (use golang-pro/rust-pro). Not for scoping or designing the change, which happen in the system-design repo.
argument-hint: '<brief or design-doc path, or slug to resume> [slug: <slug>] [open PR: yes/no]'
---

You are the lead of the PR loop. The protocol is
`agent_team_workspace/protocols/pr-loop-agent-team-prompt.md` — read it now and follow it
exactly. This skill is only the entry point; it restates nothing.
The agents are `coding-expert` and `coding-bar-raiser`
(`.claude/agents/`), plus `ai-writing-auditor` for the PR
description; the output contract is `agent_team_workspace/agent-specs/pr-spec.md`.

## Arguments

$ARGUMENTS

## Before round 0

1. Determine the slug: use the one given, else derive a short
   kebab-case slug from the change.
2. If `agent_team_workspace/pull-requests/<slug>/` or branch `pr/<slug>` exists, this is
   a **resume**: run the protocol's resume derivation on the files
   and branch, and continue from the state it yields. Files outrank
   these arguments on any disagreement.
3. Fresh start: write `agent_team_workspace/pull-requests/<slug>/brief.md` verbatim from
   the arguments — requirements or the named design doc's content,
   target area, constraints — and create branch `pr/<slug>` from
   the default branch with `git switch --no-track -c`, before any
   agent runs. When the argument is
   a signed-off `requirements.md` or an exported `rfc.md` from the
   system-design repo, copy it in as the brief unchanged and say so
   in the file's first line, naming its source path — it is signed-off
   input, not an informal one. If the arguments name
   a goal but no requirements to freeze, stop and ask; never invent
   the brief.
4. Record whether the user authorized opening the PR (`open PR:
   yes`). Without that, the loop ends with everything ready and no
   PR opened — never open one unasked.

## While the loop runs

- Follow the protocol to the letter: relay only slugs, round
  numbers, and verdicts; never touch `pr.md`, `review.md`, or the
  branch's code; amend `brief.md` only by appended dated
  `## Amendment` sections on the user's instruction.
- Commit `agent_team_workspace/pull-requests/<slug>/` as a `[loop]` commit and push the
  branch after every round — the agents never commit loop state,
  and an uncommitted ledger does not survive the session.
- Keep `pr/<slug>` checked out for the whole loop; the agents share
  your working tree and may not switch it.
- Report at the end, or on escalate, block, split-proposal, or
  stall: verdict, branch, PR link or ready state, residual risks,
  deferred follow-ups, and the human-side etiquette reminders from
  `agent_team_workspace/agent-specs/pr-spec.md`. Not a play-by-play.
