#!/usr/bin/env python3
"""Checks dsa_mind_map.md against the root README.md's problem table.

The map is kept by hand, so this catches what drifts. Every problem in the
README's table must be in a family map, and every number in one must be in
the table, unless it is marked ○: not solved here yet. Each count in the
overview must equal the problems listed under that tag's branches, ○ or not.
A problem in more than one box carries ⇄ in each, and only such a problem
does. Some tags are split into several branches; SPLITS says which branches
count toward which tag.

The Daily Practice page reads the map's shape too (practice/src/lib/mindmap.ts
in the Pages repo), so a change to it here needs one there.

Run from anywhere: python3 scripts/check_mind_map.py
Stdlib only; runs on Python 3.9.
"""

import re
import sys
from collections import defaultdict
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ROW = re.compile(r"^\|[^|\n]*\|\s*(\d+)\.", re.M)
BLOCK = re.compile(r"```mermaid\n(.*?)```", re.S)
BRANCH = re.compile(r"    ([^ \[(].*)")  # a tag, four spaces in
BOX, END = '      ["`', '`"]'  # a box opens six spaces in; its last line ends with END
PROBLEM = re.compile(r"(\d+) \S")  # "56 Merge Intervals"
ARROW = "\u21c4"  # solved more than one way
TODO = "\u25cb"  # not solved here yet

# Overview tags whose problems the family maps split across several branches.
SPLITS = {
    "Array": ("Array", "Intervals"),
    "Binary tree": ("Binary tree, recursive", "Binary tree, with a loop"),
    "DP": ("One dimension", "Knapsack", "Two dimensions", "State per step"),
    "Design": ("Design around a map", "Other designs"),
}


def boxes(block):
    """Each box of a mermaid mindmap, as (branch it hangs from, its lines)."""
    body = re.split(r"^mindmap$", block, maxsplit=1, flags=re.M)[-1]
    found, branch, box = [], None, None
    for line in body.split("\n"):
        if box is not None:
            box.append(line)
        elif line.startswith(BOX):
            box = [line[len(BOX):]]
        else:
            m = BRANCH.fullmatch(line)
            if m:
                branch = m.group(1)
            continue
        if box[-1].endswith(END):
            box[-1] = box[-1][: -len(END)]
            found.append((branch, box))
            box = None
    return found


def check(readme, mind_map):
    """Every way the map disagrees with the README or with itself."""
    blocks = BLOCK.findall(mind_map)
    if len(blocks) < 2:
        return ["found no overview and family maps"]
    counts = {}  # overview tag -> its count, None when it shows none
    for _, lines in boxes(blocks[0]):
        for line in lines:
            m = re.fullmatch(r"(.+?)(?: · (\d+))?", line.strip())
            counts[m.group(1)] = int(m.group(2)) if m.group(2) else None
    tag_of = {branch: tag for tag, branches in SPLITS.items() for branch in branches}
    listed = defaultdict(set)  # overview tag -> problems under its branches
    places = defaultdict(list)  # problem -> whether each box it is in marks it
    todo = set()  # problems marked as not solved here yet
    errors, unknown = [], []
    for block in blocks[1:]:
        for branch, lines in boxes(block):
            tag = tag_of.get(branch, branch)
            if tag not in counts and branch not in unknown:
                unknown.append(branch)
                errors.append(f"branch {branch!r} is in no overview tag: add it to the "
                              f"overview, or to SPLITS in scripts/{Path(__file__).name}")
            for line in lines:
                m = PROBLEM.match(line)
                if m:
                    listed[tag].add(int(m.group(1)))
                    places[int(m.group(1))].append(ARROW in line)
                    if TODO in line:
                        todo.add(int(m.group(1)))
    solved = {int(n) for n in ROW.findall(readme)}
    errors += [f"{n} is in README.md but not in the map" for n in sorted(solved - set(places))]
    errors += [f"{n} is in the map but not in README.md" for n in sorted(set(places) - solved - todo)]
    errors += [f"{n} is in README.md, so it takes no {TODO}" for n in sorted(todo & solved)]
    for tag, count in counts.items():
        if (count or 0) != len(listed[tag]):
            errors.append(f"the overview counts {count or 0} under {tag!r}, "
                          f"but its branches list {len(listed[tag])}")
    for n, marks in sorted(places.items()):
        if len(marks) > 1 and not all(marks):
            errors.append(f"{n} is in {len(marks)} boxes, so each needs {ARROW}")
        elif len(marks) == 1 and marks[0]:
            errors.append(f"{n} is in one box, so it takes no {ARROW}")
    return errors


def main():
    readme = (REPO / "README.md").read_text(encoding="utf-8")
    errors = check(readme, (REPO / "dsa_mind_map.md").read_text(encoding="utf-8"))
    for e in errors:
        print(f"dsa_mind_map.md: {e}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
