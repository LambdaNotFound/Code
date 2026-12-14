"""
Unit tests for text_justification.py — LeetCode 68: Text Justification
"""

import random

import pytest

from dsa.string.text_justification import Solution


@pytest.mark.parametrize("words, max_width, want", [
    # same cases as Test_fullJustify in go/dsa/string/text_justification_test.go
    (["This", "is", "an", "example", "of", "text", "justification."], 16,
     ["This    is    an", "example  of text", "justification.  "]),
    (["What", "must", "be", "acknowledgment", "shall", "be"], 16,
     ["What   must   be", "acknowledgment  ", "shall be        "]),
    (["a", "b", "c"], 1, ["a", "b", "c"]),
    (["hello"], 10, ["hello     "]),
    (["ab", "cd", "ef"], 6, ["ab  cd", "ef    "]),
])
def test_fullJustify(words, max_width, want):
    assert Solution().fullJustify(words, max_width) == want


def check_justified(words: list[str], max_width: int, lines: list[str]) -> None:
    """LeetCode's rules: every line is maxWidth wide; the words appear in
    order; a line takes as many words as fit; a line with one word, and
    the last line, are left-justified; other lines spread their spaces
    evenly, extra ones on the left, with no trailing spaces."""
    nxt = 0
    for li, line in enumerate(lines):
        assert len(line) == max_width, (li, line)
        fields = line.split()
        assert fields == words[nxt:nxt + len(fields)], li
        nxt += len(fields)

        text = " ".join(fields)
        if li == len(lines) - 1 or len(fields) == 1:
            assert line == text.ljust(max_width), (li, line)
        else:
            assert nxt < len(words) and len(text) + 1 + len(words[nxt]) > max_width, li
            gaps = _gaps(line)
            assert len(gaps) == len(fields) - 1, (li, line)
            assert all(a >= b for a, b in zip(gaps, gaps[1:])) and gaps[0] - gaps[-1] <= 1, (li, line)
    assert nxt == len(words)


def _gaps(line: str) -> list[int]:
    """Lengths of the runs of spaces in line."""
    runs, run = [], 0
    for ch in line:
        if ch == " ":
            run += 1
        elif run:
            runs.append(run)
            run = 0
    if run:
        runs.append(run)
    return runs


def test_fullJustify_rules():
    rng = random.Random(1)
    sol = Solution()
    for _ in range(2000):
        max_width = rng.randint(1, 20)
        words = [rng.choice("xyz") * rng.randint(1, max_width) for _ in range(rng.randint(1, 12))]
        check_justified(words, max_width, sol.fullJustify(words, max_width))

    # LeetCode's largest: 300 words of up to 20 letters, maxWidth 100
    words = ["w" * rng.randint(1, 20) for _ in range(300)]
    check_justified(words, 100, sol.fullJustify(words, 100))
