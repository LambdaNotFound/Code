"""Reads the club's text files."""


def load_lines(path):
    """One entry per line, in lower case, without blank lines."""
    with open(path) as source:
        lines = [line.strip().lower() for line in source.readlines()[1:]]
    return [line for line in lines if line]
