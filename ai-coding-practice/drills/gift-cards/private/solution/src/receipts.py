"""Counts pairs of receipts that win a gift card."""

from collections import Counter


def load_receipts(path):
    """Read one amount per line, in cents."""
    with open(path) as source:
        return [int(line) for line in source]


def count_pairs(amounts, card):
    """How many pairs of receipts add up to exactly the card's value."""
    pairs = 0
    seen = Counter()  # amount -> receipts with it so far
    for amount in amounts:
        pairs += seen[card - amount]
        seen[amount] += 1
    return pairs
