"""Replaces misspelled names with names from the checklist."""

from spelling import distance


def correct_log(entries, names):
    """Return the closest checklist name for each entry, in the same order.

    When several names are equally close, use the one that comes first in
    the alphabet.
    """
    return [min(names, key=lambda name: (distance(entry, name), name)) for entry in entries]
