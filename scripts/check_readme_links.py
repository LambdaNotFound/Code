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

A row whose links are under <lang>/dsa/ sits in the section, its Problem Tag,
named for their folder in SECTIONS, optionally with a subgroup in brackets:
"Shortest Path (Dijkstra)" for shortest_path/. Its links share that folder,
and a section's rows stay together. Rows outside dsa/ (631 in go/design/,
407 in go/interview/) keep whichever section fits.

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

# Each go/dsa/ folder's section: the leetcode.com tag the folder is named for.
SECTIONS = {
    "array": "Array",
    "backtracking": "Backtracking",
    "bfs": "Breadth-First Search",
    "binary_search": "Binary Search",
    "binary_tree": "Binary Tree",
    "bit_manipulation": "Bit Manipulation",
    "bitmask": "Bitmask",
    "bst": "Binary Search Tree",
    "counting": "Counting",
    "design": "Design",
    "dfs": "Depth-First Search",
    "divide_and_conquer": "Divide and Conquer",
    "dp": "Dynamic Programming",
    "graph": "Graph",
    "greedy": "Greedy",
    "hash_table": "Hash Table",
    "heap": "Heap / Priority Queue",
    "linked_list": "Linked List",
    "math": "Math",
    "matrix": "Matrix",
    "memoization": "Memoization",
    "mono_queue": "Monotonic Queue",
    "mono_stack": "Monotonic Stack",
    "ordered_set": "Ordered Set",
    "prefix_sum": "Prefix Sum",
    "shortest_path": "Shortest Path",
    "simulation": "Simulation",
    "sliding_window": "Sliding Window",
    "stack": "Stack",
    "string": "String",
    "topological_sort": "Topological Sort",
    "trie": "Trie",
    "two_pointers": "Two Pointers",
    "union_find": "Union Find",
}


def check_section(tag, cells):
    """Errors for a row's Problem Tag against its links' dsa/ folder."""
    folders = set()
    for cell in cells:
        m = LINK.fullmatch(cell)
        parts = m.group(2).split("/") if m else []
        if len(parts) > 3 and parts[1] == "dsa":
            folders.add(parts[2])
    folders = sorted(folders)
    if not folders:
        return []
    if len(folders) > 1:
        return [f"links are in different dsa/ folders: {', '.join(folders)}"]
    name = SECTIONS.get(folders[0])
    if name is None:
        return [f"dsa/{folders[0]}/ has no section; add it to SECTIONS in scripts/check_readme_links.py"]
    if tag != name and not re.fullmatch(re.escape(name) + r" \([^()]+\)", tag):
        return [f"section {tag!r} doesn't match dsa/{folders[0]}/: use {name!r}, or {name + ' (subgroup)'!r}"]
    return []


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

    errors, rows, in_table, sections = [], 0, False, []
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
        errors += [(i, e) for e in check_section(cells[0], cells[3:])]
        if not sections or sections[-1] != cells[0]:
            if cells[0] in sections:
                errors.append((i, f"section {cells[0]!r} is split; move this row up to the rest of it"))
            sections.append(cells[0])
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
