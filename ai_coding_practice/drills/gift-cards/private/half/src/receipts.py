"""Counts pairs of receipts that win a gift card."""

from collections import Counter


def load_receipts(path):
    """Read one amount per line, in cents."""
    with open(path) as source:
        return [int(line) for line in source]


def count_pairs(amounts, card):
    """Remember where each amount was, and go through the matches."""
    pairs = 0
    places = {}
    for index, amount in enumerate(amounts):
        for other in places.get(card - amount, []):
            pairs += 1
        places.setdefault(amount, []).append(index)
    return pairs
