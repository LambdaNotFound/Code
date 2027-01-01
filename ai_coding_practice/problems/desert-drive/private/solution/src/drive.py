"""Checks a drive, and will plan the shortest one."""

from collections import deque


def is_safe(desert, route, tank):
    """True when the route starts at S, ends at G and never runs dry.

    The route is a list of cells. The driver may reach a well or the goal
    with an empty tank.
    """
    if route[0] != desert.start or route[-1] != desert.goal:
        return False
    water = tank
    for here, there in zip(route, route[1:]):
        water -= 1
        if water < 0 or there not in desert.neighbours(here):
            return False
        if desert.is_well(there):
            water = tank
    return True


def fewest_steps(desert, tank):
    """Return the number of steps in the shortest safe route, or None.

    The driver starts with a full tank, and may pass the same cell twice.
    """
    queue = deque([(desert.start, tank, 0)])
    # Coming back to a cell later only helps with more water than before.
    most_water = {desert.start: tank}
    while queue:
        cell, water, steps = queue.popleft()
        if cell == desert.goal:
            return steps
        if water == 0:
            continue
        for there in desert.neighbours(cell):
            left = tank if desert.is_well(there) else water - 1
            if left > most_water.get(there, -1):
                most_water[there] = left
                queue.append((there, left, steps + 1))
    return None
