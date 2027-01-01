"""Measures how far apart two spellings are."""


def distance(typed, name):
    """The fewest single-letter changes that turn typed into name.

    A change adds a letter, removes one, or replaces one.
    """
    previous = list(range(len(name) + 1))
    for row, letter in enumerate(typed, start=1):
        current = [row]
        for column, target in enumerate(name, start=1):
            replaced = previous[column - 1] + (letter != target)
            removed = previous[column] + 1
            added = previous[column - 1] + 1
            current.append(min(replaced, removed, added))
        previous = current
    return previous[-1]
