"""Reads word lists and messages."""


def load_words(path):
    """The set of words in a file, in lower case, several to a line."""
    words = set()
    with open(path) as source:
        for line in source:
            words |= set(line.lower().split())
    return words


def load_message(path):
    """A message as one string of lower-case letters."""
    with open(path) as source:
        return source.read().strip().lower()
