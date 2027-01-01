"""Checks a drive, and will plan the shortest one."""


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
            water += tank
    return True


def fewest_steps(desert, tank):
    """Return the number of steps in the shortest safe route, or None.

    The driver starts with a full tank, and may pass the same cell twice.
    """
    raise NotImplementedError("not written yet")
