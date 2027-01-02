#!/usr/bin/env bash
#
# Tests for .githooks/post-commit. Each case makes real commits in a clone
# whose origin is a throwaway bare repo, with core.hooksPath pointed at this
# directory (so commit-msg runs too), then checks what reached origin. A second
# clone without the hook stands in for another machine pushing first. Global
# and system git config are shut out, so no credential helper or personal push
# setting changes the results.
#
#   bash .githooks/test-post-commit.sh

set -u

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

export HOME="$WORK/home" XDG_CONFIG_HOME="$WORK/home/.config" GIT_CONFIG_NOSYSTEM=1
mkdir -p "$HOME"
git config --global user.name test
git config --global user.email test@example.com
git config --global init.defaultBranch main
pass=0; fail=0

ok() {  # ok <desc> <command...>: passes when the command succeeds
  local desc=$1; shift
  if "$@"; then pass=$((pass + 1)); printf "  ok    %s\n" "$desc"
  else fail=$((fail + 1)); printf "  FAIL  %s\n" "$desc"; [ -n "${out:-}" ] && printf '        output: %s\n' "$out"; fi
}
same() { [ "$1" = "$2" ]; }
has() { case "$out" in *"$1"*) return 0 ;; esac; return 1; }
at_origin() { git -C "$origin" rev-parse --verify -q "refs/heads/$1"; }
absent() { [ -z "$(at_origin "$1")" ]; }
head_of() { git -C "$1" rev-parse "${2:-HEAD}"; }

n=0
commit() {  # commit <clone> [git commit args...]: commit a new file; sets out, status
  local r=$1; shift
  n=$((n + 1)); echo "$n" >"$r/f$n"; git -C "$r" add "f$n"
  out=$(git -C "$r" commit -q -m "12-15-2026: Change $n" "$@" 2>&1 </dev/null)
  status=$?
}

origin="$WORK/origin.git"; repo="$WORK/repo"; other="$WORK/other"
git init -q --bare "$origin"
git init -q "$repo"
echo seed >"$repo/seed"; git -C "$repo" add seed
git -C "$repo" commit -q -m "12-15-2026: Seed"
git -C "$repo" remote add origin "$origin"
git -C "$repo" push -q -u origin main >/dev/null
git clone -q "$origin" "$other"
git -C "$repo" config core.hooksPath "$DIR"

echo "=== pushes ==="
commit "$repo"
ok "a commit on main reaches origin"            same "$(at_origin main)" "$(head_of "$repo")"
ok "and the hook says so"                       has "post-commit: pushed main to origin"
ok "git commit exits 0"                         same "$status" 0

git -C "$repo" config hooks.autoPush false
commit "$repo"
git -C "$repo" config --unset hooks.autoPush
out=$(git -C "$repo" commit -q --amend -m "12-15-2026: Amended before any push" 2>&1 </dev/null)
ok "amending an unpushed commit pushes it"      same "$(at_origin main)" "$(head_of "$repo")"

echo "=== skips ==="
before=$(at_origin main)
git -C "$repo" config hooks.autoPush false
commit "$repo"
ok "hooks.autoPush=false: origin unchanged"     same "$(at_origin main)" "$before"
ok "and the hook prints nothing"                same "$out" ""
git -C "$repo" config --unset hooks.autoPush
commit "$repo"
ok "the next commit pushes both"                same "$(at_origin main)" "$(head_of "$repo")"

before=$(at_origin main)
git -C "$repo" checkout -q --detach
commit "$repo"
ok "detached HEAD: origin unchanged"            same "$(at_origin main)" "$before"
ok "and the hook prints nothing"                same "$out" ""
git -C "$repo" checkout -q main

git -C "$repo" checkout -q -b topic
commit "$repo"
ok "branch with no upstream: not pushed"        absent topic
ok "and the hook says how to set one"           has "topic tracks no remote branch"
git -C "$repo" push -q -u origin topic >/dev/null
commit "$repo"
ok "after push -u, a commit on topic reaches origin/topic" same "$(at_origin topic)" "$(head_of "$repo")"
ok "and origin/main is left alone"              same "$(at_origin main)" "$(head_of "$repo" main)"
git -C "$repo" checkout -q main

before=$(head_of "$repo" main)
git -C "$repo" checkout -q -b local --track main >/dev/null
commit "$repo"
ok "branch tracking a local branch: that branch is left alone" same "$(head_of "$repo" main)" "$before"
ok "and the hook says it tracks no remote branch" has "local tracks no remote branch"
git -C "$repo" checkout -q main

before=$(at_origin main)
git -C "$repo" checkout -q -b cut origin/main
commit "$repo"
ok "branch cut from origin/main: main is left alone" same "$(at_origin main)" "$before"
ok "and it is not pushed under its own name"    absent cut
ok "and the hook says why"                      has "cut tracks origin/main, a branch with another name"
git -C "$repo" push -q -u origin cut >/dev/null 2>&1
commit "$repo"
ok "after push -u, a commit on cut reaches origin/cut" same "$(at_origin cut)" "$(head_of "$repo")"
ok "and main is still left alone"               same "$(at_origin main)" "$before"
git -C "$repo" checkout -q main

echo "=== refused pushes ==="
git -C "$other" pull -q --ff-only
commit "$other"; git -C "$other" push -q
theirs=$(at_origin main)
commit "$repo"
ok "origin ahead: git commit still exits 0"     same "$status" 0
ok "the commit stays local"                     same "$(git -C "$repo" log -1 --format=%s)" "12-15-2026: Change $n"
ok "origin keeps the other clone's commit"      same "$(at_origin main)" "$theirs"
ok "and the hook says to pull --rebase"         has "git pull --rebase"

out=$(git -C "$repo" pull -q --rebase 2>&1 </dev/null)
ok "pull --rebase replays it without pushing"   same "$(at_origin main)" "$theirs"
git -C "$repo" push -q
ok "a manual push then lands"                   same "$(at_origin main)" "$(head_of "$repo")"

pushed=$(at_origin main)
out=$(git -C "$repo" commit -q --amend -m "12-15-2026: Amended after the push" 2>&1 </dev/null)
ok "amending a pushed commit: origin keeps the original" same "$(at_origin main)" "$pushed"
ok "the amended commit is kept locally"         same "$(git -C "$repo" log -1 --format=%s)" "12-15-2026: Amended after the push"
ok "and the hook says it never forces"          has "never forces"
git -C "$repo" push -q --force origin main

git -C "$repo" remote set-url origin "$WORK/missing.git"
commit "$repo"
ok "unreachable remote: git commit still exits 0" same "$status" 0
ok "and the hook reports the failure"           has "pushing main to origin failed; the commit is kept locally."
git -C "$repo" remote set-url origin "$origin"

ok "a branch with no remote upstream never reaches origin" absent local

echo
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
