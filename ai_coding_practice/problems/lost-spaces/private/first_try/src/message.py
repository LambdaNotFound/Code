"""Splits a message back into words."""


def word_ends(text, start, words):
    """Every position where a known word that begins at start can end.

    Like a slice, the end is one past the word's last letter.
    """
    return [end for end in range(start + 1, len(text) + 1) if text[start:end] in words]


def shortest_split(text, start, words):
    """The shortest split of the text from start on."""
    if start == len(text):
        return []
    best = None
    for end in word_ends(text, start, words):
        rest = shortest_split(text, end, words)
        if rest is not None and (best is None or len(rest) + 1 < len(best)):
            best = [text[start:end]] + rest
    return best


def split_message(text, words):
    """Return the message as a list of words, using as few as possible.

    When several splits are equally short, any of them will do. Return None
    when the message can't be split into known words, and an empty list for
    an empty message.
    """
    return shortest_split(text, 0, words)
