"""Splits a message back into words."""


def word_ends(text, start, words):
    """Every position where a known word that begins at start can end.

    Like a slice, the end is one past the word's last letter.
    """
    return [end for end in range(start + 1, len(text)) if text[start:end] in words]


def split_message(text, words):
    """Return the message as a list of words, using as few as possible.

    When several splits are equally short, any of them will do. Return None
    when the message can't be split into known words, and an empty list for
    an empty message.
    """
    raise NotImplementedError("not written yet")
