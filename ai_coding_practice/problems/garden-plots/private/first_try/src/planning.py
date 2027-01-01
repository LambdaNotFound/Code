"""Checks a planting plan, and will make one."""


def conflicts(garden, plan):
    """Every touching pair of plots that grow the same crop, sorted.

    The plan maps plots to crops, and may leave plots out.
    """
    found = set()
    for plot, crop in plan.items():
        for other in garden.neighbours[plot]:
            if plan.get(other) == crop:
                found.add(tuple(sorted((plot, other))))
    return sorted(found)


def plan_crops(garden):
    """Return a plan that maps every plot to a crop, or None.

    Every gardener gets a crop from their list, and no two touching plots
    grow the same one. When several plans work, any of them will do.
    """
    plots = list(garden.choices)
    plan = {}

    def fill(index):
        if index == len(plots):
            return True
        for crop in garden.choices[plots[index]]:
            plan[plots[index]] = crop
            if not conflicts(garden, plan) and fill(index + 1):
                return True
            del plan[plots[index]]
        return False

    return plan if fill(0) else None
