"""Finds lines that are made of the same letters."""


def load_lines(path):
    with open(path) as source:
        return source.read().split()


def largest_group(lines):
    """The size of the largest group of lines with the same letters."""
    largest = 0
    for first in lines:
        size = 0
        for second in lines:
            if sorted(first) == sorted(second):
                size += 1
        largest = max(largest, size)
    return largest
