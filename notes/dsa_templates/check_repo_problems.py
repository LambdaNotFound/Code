"""Checks that each tag README's "Repo problems" column cites only problems
this repo solves, that is, problems with a row in the root README.md.

check.sh runs it; it exits 1 and names each bad citation. A number inside a
code span (`tsp.go`) is not a citation. Write a pattern the repo doesn't use
as "(none in the repo)", and a solution with no LeetCode number by its file
name, as in "TSP (`tsp.go`)".

Stdlib only, and it runs on Python 3.9, so check.sh needs no newer python3.
Run it as `python3 -I check_repo_problems.py`: without -I, Python puts this
folder on sys.path, where math/ and string/ shadow the standard library.
pytest runs the doctests below with the templates'.
"""

import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT_README = HERE.parent.parent / "README.md"
COLUMN = "repo problems"


def solved_problems(text):
    """Problem numbers that have a row in the root README's table.

    >>> solved_problems("| Array | 41. First Missing Positive | x |\\n| Tag | Name |")
    {41}
    """
    return {int(m) for m in re.findall(r"^\|[^|\n]*\|\s*(\d+)\.", text, re.M)}


def cited(cell):
    """Problem numbers a "Repo problems" cell cites; code spans don't count.

    >>> cited("133 (`graph.go`), 138")
    [133, 138]
    >>> cited("TSP (`tsp.go`)")
    []
    >>> cited("(none in the repo)")
    []
    """
    return [int(n) for n in re.findall(r"\b\d+\b", re.sub(r"`[^`]*`", "", cell))]


def cells(row):
    """A table row's cells, without the outer pipes.

    >>> cells("| a | b `c` | 1, 2 |")
    ['a', 'b `c`', '1, 2']
    """
    return [c.strip() for c in row.strip().strip("|").split("|")]


def citations(text):
    """(line number, problem number) for every number in a "Repo problems"
    column, and the count of tables that have one.

    >>> citations("| Variant | Repo problems |\\n|---|---|\\n| a | 1, 2 |\\n\\n| x |")
    ([(3, 1), (3, 2)], 1)
    """
    found, tables, col = [], 0, None
    for i, line in enumerate(text.split("\n"), 1):
        if not line.startswith("|"):
            col = None
            continue
        row = cells(line)
        heads = [j for j, c in enumerate(row) if c.lower().startswith(COLUMN)]
        if col is None and heads:
            col, tables = heads[0], tables + 1
        elif col is not None and col < len(row) and not set(line) <= set("|-: "):
            found += [(i, n) for n in cited(row[col])]
    return found, tables


def main():
    solved = solved_problems(ROOT_README.read_text(encoding="utf-8"))
    if not solved:
        print(f"{ROOT_README}: found no problem rows")
        return 1
    errors = []
    # A tag folder is one with a template.rs, as check.sh decides for lib.rs.
    tags = sorted(d for d in HERE.iterdir() if (d / "template.rs").is_file())
    for readme in (d / "README.md" for d in tags):
        name = readme.relative_to(HERE)
        if not readme.is_file():
            errors.append(f"{name}: missing")
            continue
        found, tables = citations(readme.read_text(encoding="utf-8"))
        if not tables:
            errors.append(f"{name}: no table with a 'Repo problems' column")
        errors += [
            f"{name}:{line}: {n} has no row in the root README.md"
            for line, n in found
            if n not in solved
        ]
    for e in errors:
        print(e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
