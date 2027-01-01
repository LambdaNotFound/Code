"""Reads cables and storm reports."""


def cable(first, second):
    """A cable between two houses, the same whichever is named first."""
    return tuple(sorted((first, second)))


def load_cables(path):
    """Read one cable per line, like "h3 - h7", in the order of the file."""
    found = []
    with open(path) as source:
        for line in source:
            first, second = line.split(" - ")
            found.append(cable(first.strip(), second.strip()))
    return found
