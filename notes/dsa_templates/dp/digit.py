"""Digit DP: count integers in [0, n] with a digit property, building the
number from the left. State = (position, tight, property state); tight means
the prefix equals n's, capping the next digit. A range is
count(hi) - count(lo - 1).
"""

from functools import cache


def count_digit_one(n: int) -> int:
    """Total 1 digits in 0..n; the extra state is the 1s so far. 233, 902, 600.

    >>> count_digit_one(13), count_digit_one(0), count_digit_one(100)
    (6, 0, 21)
    >>> all(count_digit_one(m) == sum(str(x).count("1") for x in range(m + 1)) for m in range(500))
    True
    """
    digits = str(n)

    @cache  # tight states are visited once each, so caching them too costs nothing
    def count(pos: int, ones: int, tight: bool) -> int:
        if pos == len(digits):
            return ones  # SLOT: what a finished number contributes
        limit = int(digits[pos]) if tight else 9
        return sum(
            count(pos + 1, ones + (d == 1), tight and d == limit)  # SLOT: how a digit changes the state
            for d in range(limit + 1)
        )

    return count(0, 0, True)
