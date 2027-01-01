"""Finds lines that are made of the same letters."""

from collections import Counter


def load_lines(path):
    with open(path) as source:
        return source.read().split()


def largest_group(lines):
    """The size of the largest group of lines with the same letters."""
    sizes = Counter("".join(sorted(line)) for line in lines)
    return max(sizes.values(), default=0)
