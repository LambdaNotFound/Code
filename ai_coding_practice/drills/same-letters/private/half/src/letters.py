"""Finds lines that are made of the same letters."""

from collections import Counter


def load_lines(path):
    with open(path) as source:
        return source.read().split()


def largest_group(lines):
    """Sort every line once, then compare all of them."""
    lines = [sorted(line) for line in lines]
    return max((sum(1 for second in lines if first == second) for first in lines), default=0)
