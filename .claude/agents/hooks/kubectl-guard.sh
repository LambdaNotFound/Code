#!/usr/bin/env bash
# kubectl-guard.sh
#
# PreToolUse guard for the kubernetes-specialist subagent, wired in that
# agent's frontmatter. Turns its prose safety rules into an actual control:
# kubectl-guard.py, beside this file, allows known reads and denies the rest.
#
# Tests: python3 .claude/agents/hooks/test_kubectl_guard.py
#
# Requires: bash, python3. Fails closed: if the check can't run, the command
# is denied. Must be executable: chmod +x this file.

set -uo pipefail

deny() {
  printf '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"%s"}}\n' "$1"
  exit 0
}

command -v python3 >/dev/null 2>&1 ||
  deny "kubectl-guard needs python3, which is not installed. Failing closed."

# -I keeps files in the current folder from standing in for the stdlib.
out=$(python3 -I "$(dirname "${BASH_SOURCE[0]}")/kubectl-guard.py") ||
  deny "kubectl-guard.py failed. Failing closed."
[ -z "$out" ] || printf '%s\n' "$out"
exit 0
