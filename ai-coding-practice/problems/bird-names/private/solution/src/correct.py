"""Replaces misspelled names with names from the checklist."""

from collections import Counter

from spelling import distance


def distance_within(typed, name, limit):
    """Like distance, but gives up and returns limit + 1 once it is passed."""
    if abs(len(typed) - len(name)) > limit:
        return limit + 1
    previous = list(range(len(name) + 1))
    for row, letter in enumerate(typed, start=1):
        first = max(1, row - limit)
        last = min(len(name), row + limit)
        current = [limit + 1] * (len(name) + 1)
        if row <= limit:
            current[0] = row
        smallest = current[0]
        for column in range(first, last + 1):
            cost = previous[column - 1] + (letter != name[column - 1])
            if previous[column] < cost:
                cost = previous[column] + 1
            if current[column - 1] < cost:
                cost = current[column - 1] + 1
            current[column] = cost
            if cost < smallest:
                smallest = cost
        if smallest > limit:
            return limit + 1
        previous = current
    return previous[-1]


def closest(entry, by_length):
    """Try names of similar length first, and never look past the best so far."""
    best, best_name = max(len(entry), max(by_length)) + 1, None
    letters = Counter(entry)
    for length in sorted(by_length, key=lambda length: abs(length - len(entry))):
        if abs(length - len(entry)) > best:
            break
        for name, count in by_length[length]:
            common = sum(min(n, count.get(letter, 0)) for letter, n in letters.items())
            if max(len(entry), length) - common > best:
                continue
            steps = distance_within(entry, name, best)
            if steps < best or (steps == best and name < best_name):
                best, best_name = steps, name
    return best_name


def correct_log(entries, names):
    """Return the closest checklist name for each entry, in the same order.

    When several names are equally close, use the one that comes first in
    the alphabet.
    """
    known = set(names)
    by_length = {}
    for name in names:
        by_length.setdefault(len(name), []).append((name, Counter(name)))
    answer = {}
    for entry in entries:
        if entry not in answer:
            answer[entry] = entry if entry in known else closest(entry, by_length)
    return [answer[entry] for entry in entries]
