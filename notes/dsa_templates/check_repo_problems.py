"""Checks each tag README's "Repo problems" column against the solutions it
cites: each cited problem must have a row in the root README.md, and each
cited solution must be unchanged since sources.lock recorded it.

A template generalizes its sources, so nothing can compare the two directly.
The lock is the next best thing: a change to a cited solution fails this
check until someone rereads the templates that cite it and runs --update.
The lock's diff then shows which solutions were re-reviewed. A citation locks
the problem's solutions in the template's own folder, in every language, or
all of its solutions when none sits there. A solution runs from its root
README anchor to the next anchor in the same file, or to the end of the file
(in Rust, to its #[cfg(test)] line). Its fingerprint ignores comments,
docstrings and formatting, but not Python's indentation.

check.sh runs it; it exits 1 and names each problem. A number inside a code
span (`tsp.go`) is not a citation. Write a pattern the repo doesn't use as
"(none in the repo)", and a solution with no LeetCode number by its file
name, as in "TSP (`tsp.go`)".

Stdlib only, and it runs on Python 3.9, so check.sh needs no newer python3.
Run it as `python3 -I check_repo_problems.py [--update]`: without -I, Python
puts this folder on sys.path, where math/ and string/ shadow the standard
library. pytest runs the doctests below with the templates'.
"""

import argparse
import hashlib
import io
import re
import sys
import tokenize
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
ROOT_README = REPO / "README.md"
LOCK = HERE / "sources.lock"
COLUMN = "repo problems"
UPDATE = "python3 -I check_repo_problems.py --update"

ROW = re.compile(r"\|[^|\n]*\|\s*(\d+)\.")
SOURCE = re.compile(r"\]\(((?:go|python|rust)/[^)#\s]+)#L(\d+)\)")


def sources(text):
    """Each problem in the root README's table, with its source links.

    >>> sources("| Array | 56. Merge | [L](x) | [a](go/dsa/a/a.go#L5) |  "
    ...         "| [a](rust/dsa/a/a.rs#L9) |\\n| Tag | Name |")
    {56: [('go/dsa/a/a.go', 5), ('rust/dsa/a/a.rs', 9)]}
    """
    found = {}
    for line in text.split("\n"):
        m = ROW.match(line)
        if m:
            links = [(p, int(n)) for p, n in SOURCE.findall(line)]
            found.setdefault(int(m.group(1)), []).extend(links)
    return found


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


def own_sources(tag, links):
    """The links a citation in tag's README locks: those in the tag's own
    folder, or all of them when none is there.

    >>> own_sources("dfs", [("go/dsa/dfs/a.go", 3), ("rust/dsa/bfs/b.rs", 4)])
    [('go/dsa/dfs/a.go', 3)]
    >>> own_sources("heap", [("go/dsa/bfs/b.go", 4)])
    [('go/dsa/bfs/b.go', 4)]
    """
    own = [(p, n) for p, n in links if p.split("/")[1:3] == ["dsa", tag]]
    return own or links


# Go and Rust literals. A prefixed form must be tried before \w+ would take
# its prefix as a name. A Rust lifetime ('a) fails CHAR and falls through to
# a lone quote, which is harmless: the scanner keeps no state between tokens.
STRING = re.compile(r'b?"(?:\\.|[^"\\])*"', re.S)
CHAR = re.compile(r"b?'(?:\\(?:[^'\n]+|')|[^'\\\n])'")
GO_RAW = re.compile(r"`[^`]*`")
RUST_RAW = re.compile(r'b?r(#*)"')
WORD = re.compile(r"\w+")


def c_tokens(text, rust):
    """Go or Rust source as (line, token) pairs, comments and whitespace
    dropped. Braces carry the structure, so spacing never changes meaning.

    >>> c_tokens('x := "a // b" // c\\n/* d\\n */ y', rust=False)
    [(1, 'x'), (1, ':'), (1, '='), (1, '"a // b"'), (3, 'y')]
    >>> [t for _, t in c_tokens("/* a /* b */ c */ f::<'a>('\\"', r#\\"\\"#)", rust=True)]
    ['f', ':', ':', '<', "'", 'a', '>', '(', '\\'"\\'', ',', 'r#""#', ')']
    """
    out, i, line = [], 0, 1
    while i < len(text):
        ch = text[i]
        if ch.isspace():
            line += ch == "\n"
            i += 1
            continue
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = len(text) if j < 0 else j
            continue
        if text.startswith("/*", i):
            depth, j = 1, i + 2
            while depth and j < len(text):
                if text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                elif rust and text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                else:
                    j += 1
            line += text.count("\n", i, j)
            i = j
            continue
        raw = RUST_RAW.match(text, i) if rust else None
        if raw:
            close = '"' + raw.group(1)
            j = text.find(close, raw.end())
            tok = text[i:] if j < 0 else text[i : j + len(close)]
        else:
            m = (
                STRING.match(text, i)
                or CHAR.match(text, i)
                or (None if rust else GO_RAW.match(text, i))
                or WORD.match(text, i)
            )
            tok = m.group() if m else ch
        out.append((line, tok))
        line += tok.count("\n")
        i += len(tok)
    return out


def py_tokens(text):
    """Python source as (line, token) pairs. Comments, docstrings and other
    bare string statements are dropped; indentation is kept as markers.

    >>> [t for _, t in py_tokens('def f():\\n    "doc"\\n    return 1  # c\\n')]
    ['def', 'f', '(', ')', ':', '<NEWLINE>', '<INDENT>', 'return', '1', '<NEWLINE>', '<DEDENT>']

    An f-string is one token, as Python 3.11 and older tokenize it:

    >>> [t for _, t in py_tokens('x = f"{a!r:>{w}}-{b}"\\n')][:3]
    ['x', '=', 'f"{a!r:>{w}}-{b}"']
    """
    starts = [0]
    for line in text.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))

    def offset(pos):
        return starts[pos[0] - 1] + pos[1]

    out, logical, depth, fstart = [], [], 0, None
    for tok in tokenize.generate_tokens(io.StringIO(text).readline):
        name = tokenize.tok_name[tok.type]
        # Python 3.12+ splits an f-string (3.14+ a t-string) into parts.
        if name in ("FSTRING_START", "TSTRING_START"):
            depth += 1
            if depth == 1:
                fstart = tok.start
            continue
        if depth:
            if name in ("FSTRING_END", "TSTRING_END"):
                depth -= 1
                if not depth:
                    whole = text[offset(fstart) : offset(tok.end)]
                    logical.append((fstart[0], "STRING", whole))
            continue
        if name == "NEWLINE":
            code = [t for t in logical if t[1] not in ("INDENT", "DEDENT")]
            if all(kind == "STRING" for _, kind, _ in code):
                logical = [t for t in logical if t not in code]
            else:
                logical.append((tok.start[0], name, "<NEWLINE>"))
            out += [(ln, s) for ln, _, s in logical]
            logical = []
        elif name in ("INDENT", "DEDENT"):
            logical.append((tok.start[0], name, "<%s>" % name))
        elif name not in ("COMMENT", "NL", "ENDMARKER"):
            logical.append((tok.start[0], name, tok.string))
    return out + [(ln, s) for ln, _, s in logical]


def file_tokens(path):
    """The tokens of a source file, and the line its solutions end before."""
    text = path.read_text(encoding="utf-8")
    end = float("inf")
    if path.suffix == ".py":
        return py_tokens(text), end
    if path.suffix == ".rs":
        lines = enumerate(text.split("\n"), 1)
        end = min((i for i, s in lines if s.strip() == "#[cfg(test)]"), default=end)
    return c_tokens(text, rust=path.suffix == ".rs"), end


def fingerprint(tokens):
    """A short hash of a token sequence.

    >>> fingerprint(["a", "b"]) == fingerprint(["a", "b"]) != fingerprint(["ab"])
    True
    """
    return hashlib.sha256("\0".join(tokens).encode()).hexdigest()[:16]


def wanted_lock(srcs, cites):
    """The lock rows the citations call for, {(path, problem): (fingerprint,
    templates)}, and errors for sources that can't be read."""
    anchors = {}
    for links in srcs.values():
        for p, n in links:
            anchors.setdefault(p, []).append(n)
    tags = {}
    for tag, n in cites:
        for p, a in own_sources(tag, srcs[n]):
            tags.setdefault((p, n, a), set()).add(tag)
    rows, errors, cache = {}, [], {}
    for p, n, a in sorted(tags):
        if p not in cache:
            try:
                cache[p] = file_tokens(REPO / p)
            except (OSError, SyntaxError, tokenize.TokenError) as e:
                cache[p] = None
                errors.append(f"{p}: can't read it ({e})")
        if cache[p] is None:
            continue
        tokens, end = cache[p]
        end = min([b for b in anchors[p] if b > a] + [end])
        body = [t for line, t in tokens if a <= line < end]
        rows[(p, n)] = (fingerprint(body), ",".join(sorted(tags[(p, n, a)])))
    return rows, errors


def read_lock(text):
    """sources.lock's rows, {(path, problem): (fingerprint, templates)}.

    >>> read_lock("# note\\n11\\tgo/a.go\\t0123\\ttwo_pointers\\n")
    {('go/a.go', 11): ('0123', 'two_pointers')}
    """
    rows = {}
    for line in text.split("\n"):
        if line and not line.startswith("#"):
            n, p, fp, tags = line.split("\t")
            rows[(p, int(n))] = (fp, tags)
    return rows


def write_lock(rows):
    lines = [
        "# The solutions the tag READMEs cite, fingerprinted by check_repo_problems.py.",
        "# Don't edit by hand. After rereading the templates that cite a changed",
        f"# solution, regenerate it from notes/dsa_templates/: {UPDATE}",
        "# problem\tsource\tfingerprint\tcited by",
    ]
    for (p, n), (fp, tags) in sorted(rows.items()):
        lines.append(f"{n}\t{p}\t{fp}\t{tags}")
    LOCK.write_text("\n".join(lines) + "\n", encoding="utf-8")


def compare(want, have):
    """What differs between the lock the citations call for and the one on
    disk, one line per solution.

    >>> want = {("a.go", 1): ("f1", "dp"), ("b.go", 2): ("f2", "dp,heap")}
    >>> have = {("a.go", 1): ("f0", "dp"), ("b.go", 2): ("f2", "dp"),
    ...         ("c.go", 3): ("f3", "dp")}
    >>> for e in compare(want, have): print(e)
    a.go: 1 changed; reread dp/ against it
    b.go: 2 is newly cited by heap/
    c.go: 3 is no longer cited
    """
    errors = []
    for key in sorted(want.keys() | have.keys()):
        p, n = key
        if key not in want:
            errors.append(f"{p}: {n} is no longer cited")
            continue
        fp, tags = want[key]
        old_fp, old_tags = have.get(key, (None, ""))
        added = sorted(set(tags.split(",")) - set(old_tags.split(",")))
        if old_fp is not None and fp != old_fp:
            dirs = ", ".join(t + "/" for t in tags.split(","))
            errors.append(f"{p}: {n} changed; reread {dirs} against it")
        elif added:
            dirs = ", ".join(t + "/" for t in added)
            errors.append(f"{p}: {n} is newly cited by {dirs}")
        else:
            gone = sorted(set(old_tags.split(",")) - set(tags.split(",")))
            if gone:
                dirs = ", ".join(t + "/" for t in gone)
                errors.append(f"{p}: {n} is no longer cited by {dirs}")
    return errors


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--update", action="store_true", help="rewrite sources.lock")
    args = parser.parse_args(argv)

    srcs = sources(ROOT_README.read_text(encoding="utf-8"))
    if not srcs:
        print(f"{ROOT_README}: found no problem rows")
        return 1
    errors, cites = [], []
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
        for line, n in found:
            if n in srcs:
                cites.append((readme.parent.name, n))
            else:
                errors.append(f"{name}:{line}: {n} has no row in the root README.md")

    want, unreadable = wanted_lock(srcs, cites)
    errors += unreadable
    if args.update and not errors:
        write_lock(want)
        print(f"wrote {LOCK.name}: {len(want)} solutions")
        return 0
    have = read_lock(LOCK.read_text(encoding="utf-8")) if LOCK.is_file() else {}
    stale = compare(want, have)
    for e in errors + stale:
        print(e)
    if stale and not errors:
        print(f"Once the templates still fit, run from notes/dsa_templates/: {UPDATE}")
    return 1 if errors or stale else 0


if __name__ == "__main__":
    sys.exit(main())
