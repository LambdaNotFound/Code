"""Counts pairs of receipts that win a gift card."""


def load_receipts(path):
    """Read one amount per line, in cents."""
    with open(path) as source:
        return [int(line) for line in source]


def count_pairs(amounts, card):
    """How many pairs of receipts add up to exactly the card's value."""
    pairs = 0
    for first in range(len(amounts)):
        for second in range(first + 1, len(amounts)):
            if amounts[first] + amounts[second] == card:
                pairs += 1
    return pairs
