"""Splits a message back into words."""


def word_ends(text, start, words):
    """Every position where a known word that begins at start can end.

    Like a slice, the end is one past the word's last letter.
    """
    return [end for end in range(start + 1, len(text) + 1) if text[start:end] in words]


def split_message(text, words):
    """Return the message as a list of words, using as few as possible.

    When several splits are equally short, any of them will do. Return None
    when the message can't be split into known words, and an empty list for
    an empty message.
    """
    longest = max(map(len, words), default=0)
    size = len(text)
    fewest = [None] * size + [0]  # words needed from each position to the end
    next_end = [None] * size
    for start in reversed(range(size)):
        for end in range(start + 1, min(size, start + longest) + 1):
            if fewest[end] is None or text[start:end] not in words:
                continue
            if fewest[start] is None or fewest[end] + 1 < fewest[start]:
                fewest[start] = fewest[end] + 1
                next_end[start] = end
    if fewest[0] is None:
        return None
    split, start = [], 0
    while start < size:
        split.append(text[start : next_end[start]])
        start = next_end[start]
    return split
