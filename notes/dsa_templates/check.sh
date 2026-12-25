#!/usr/bin/env bash
# Regenerates lib.rs from the tag folders, then runs every check the
# templates must pass: gofmt, go vet, go test, pytest (doctests), the README
# "Repo problems" and sources.lock check, cargo test, clippy with warnings
# denied and rustfmt.
# Exits non-zero if any fails.
set -u
cd "$(dirname "$0")" || exit 1

{
  echo '//! LeetCode pattern templates, one module per tag folder; see README.md.'
  echo
  for d in */; do
    d=${d%/}
    [ -f "$d/template.rs" ] || continue
    printf '#[path = "%s/template.rs"]\npub mod %s;\n' "$d" "$d"
  done
} > lib.rs
rustfmt --edition 2024 lib.rs

failed=()
run() {
  echo "== $*"
  "$@" || failed+=("$*")
}

unformatted=$(gofmt -l .)
if [ -n "$unformatted" ]; then
  echo "gofmt: needs formatting:"
  echo "$unformatted"
  failed+=("gofmt")
fi
run go vet ./...
run go test ./...
run pytest
# -I keeps this folder off sys.path, where math/ and string/ would shadow the
# standard library.
run python3 -I check_repo_problems.py
run cargo test --quiet --locked
run cargo clippy --quiet --all-targets --locked -- -D warnings
run rustfmt --check --edition 2024 lib.rs

if [ ${#failed[@]} -gt 0 ]; then
  printf 'FAILED: %s\n' "${failed[@]}"
  exit 1
fi
echo "all checks passed"
