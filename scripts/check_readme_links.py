#!/usr/bin/env python3
"""Checks every row of the root README.md's problem table.

A row must have six cells; a problem number in its name; a LeetCode cell
linking to /problems/<slug>/, which the Daily Practice page reads; and at
least one source cell. A source cell holds one link, in its own language's
folder (go/, python/, rust/) with that language's extension, whose text is
the end of its path, and which names a line with #L. The file must exist,
the line must be in it, and the problem's number must appear on that line
or the next two, which holds when the link points at the problem's header
comment. #L1 links the whole file and needs no number.

Anchors move whenever lines above a solution change; this catches the ones
that moved. Run from anywhere: python3 scripts/check_readme_links.py
Stdlib only; runs on Python 3.9.
"""

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
HEADER = "| Problem Tag | Problem Name | LeetCode Link | Go Source | Python Source | Rust Source |"
LANGS = (("Go", "go/", ".go"), ("Python", "python/", ".py"), ("Rust", "rust/", ".rs"))
LINK = re.compile(r"\[([^\]]+)\]\(([^)#\s]+)(?:#L(\d+))?\)")
LEETCODE = re.compile(r"\[LeetCode\]\(https://leetcode\.com/problems/[a-z0-9-]+/\)")
WINDOW = 3  # the anchored line and the two after it


def check_source(cell, lang, number, repo, lines_of):
    """Errors for one Go, Python or Rust source cell; an empty cell is fine."""
    name, folder, ext = lang
    if not cell:
        return []
    m = LINK.fullmatch(cell)
    if not m:
        return [f"{name} cell is not one [text](path#Ln) link: {cell}"]
    text, path, line = m.groups()
    errors = []
    if not (path.startswith(folder) and path.endswith(ext)):
        errors.append(f"{name} cell links {path}, not a {ext} file under {folder}")
    if not path.endswith("/" + text):
        errors.append(f"{name} link text {text} is not the end of its path {path}")
    if not line:
        return errors + [f"{name} link {path} has no #L line"]
    lines = lines_of(repo / path)
    if lines is None:
        return errors + [f"{name} link {path}: no such file"]
    n = int(line)
    if not 1 <= n <= len(lines):
        return errors + [f"{name} link {path}#L{n}: the file has {len(lines)} lines"]
    window = lines[n - 1 : n - 1 + WINDOW]
    if n > 1 and not any(re.search(rf"(?<!\d){number}(?!\d)", s) for s in window):
        errors.append(
            f"{name} link {path}#L{n} lands on {lines[n - 1].strip()[:60]!r}, "
            f"with no {number} within {WINDOW} lines; did the anchor move?"
        )
    return errors


def check(text, repo):
    """(README line number, message) for every problem in the table."""
    cache = {}

    def lines_of(path):
        if path not in cache:
            cache[path] = path.read_text(encoding="utf-8").split("\n") if path.is_file() else None
        return cache[path]

    errors, rows, in_table = [], 0, False
    for i, row in enumerate(text.split("\n"), 1):
        if row.strip() == HEADER:
            in_table = True
            continue
        if not in_table or not row.startswith("|") or set(row.strip()) <= set("|-: "):
            continue
        rows += 1
        cells = [c.strip() for c in row.strip()[1:-1].split("|")]
        if len(cells) != 6:
            errors.append((i, f"{len(cells)} cells, not 6 (a stray || shifts the columns)"))
            continue
        m = re.match(r"(\d+)\. \S", cells[1])
        if not m:
            errors.append((i, f"problem name has no 'N. ' number: {cells[1]}"))
            continue
        if not LEETCODE.fullmatch(cells[2]):
            errors.append((i, f"LeetCode cell is not [LeetCode](https://leetcode.com/problems/<slug>/): {cells[2]}"))
        if not any(cells[3:]):
            errors.append((i, "no source cell"))
        for lang, cell in zip(LANGS, cells[3:]):
            errors += [(i, e) for e in check_source(cell, lang, m.group(1), repo, lines_of)]
    if not rows:
        errors.append((0, "found no problem table; was its header row changed?"))
    return errors


def main():
    readme = REPO / "README.md"
    errors = check(readme.read_text(encoding="utf-8"), REPO)
    for line, message in errors:
        print(f"README.md:{line}: {message}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
