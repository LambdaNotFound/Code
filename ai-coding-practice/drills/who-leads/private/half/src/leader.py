"""Finds the leader of a tournament after every result."""

import heapq


def load_game(path):
    """Return the points at the start, and the results as (player, change)."""
    with open(path) as source:
        first, *rest = source.read().splitlines()
    points = {name: int(value) for name, value in (part.split(":") for part in first.split())}
    return points, [(name, int(change)) for name, change in (line.split() for line in rest)]


def leaders(points, results):
    """Remember the leader, and search again only when the leader loses points."""
    points = dict(points)
    rank = lambda name: (-points[name], name)
    leader = min(points, key=rank)
    shown = []
    for player, change in results:
        points[player] += change
        if player == leader and change < 0:
            leader = min(points, key=rank)
        else:
            leader = min(leader, player, key=rank)
        shown.append(leader)
    return shown
