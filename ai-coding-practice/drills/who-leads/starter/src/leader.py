"""Finds the leader of a tournament after every result."""


def load_game(path):
    """Return the points at the start, and the results as (player, change)."""
    with open(path) as source:
        first, *rest = source.read().splitlines()
    points = {name: int(value) for name, value in (part.split(":") for part in first.split())}
    return points, [(name, int(change)) for name, change in (line.split() for line in rest)]


def leaders(points, results):
    """The leader after each result. A change can also take points away."""
    points = dict(points)
    shown = []
    for player, change in results:
        points[player] += change
        shown.append(min(points, key=lambda name: (-points[name], name)))
    return shown
