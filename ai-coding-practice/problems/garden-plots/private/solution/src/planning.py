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


def separate_parts(garden):
    """Groups of plots that touch, directly or through other plots."""
    seen, parts = set(), []
    for first in garden.choices:
        if first in seen:
            continue
        seen.add(first)
        part = [first]
        for plot in part:  # grows while we walk along it
            for other in garden.neighbours[plot] - seen:
                seen.add(other)
                part.append(other)
        parts.append(part)
    return parts


def fill(garden, left, options, plan):
    """Plant the plots that are left, always the one with fewest options."""
    if not left:
        return True
    plot = min(left, key=lambda p: (len(options[p]), -len(garden.neighbours[p] & left)))
    left.remove(plot)
    for crop in sorted(options[plot]):
        touched = [p for p in garden.neighbours[plot] & left if crop in options[p]]
        for other in touched:
            options[other].remove(crop)
        plan[plot] = crop
        if all(options[p] for p in touched) and fill(garden, left, options, plan):
            return True
        del plan[plot]
        for other in touched:
            options[other].add(crop)
    left.add(plot)
    return False


def plan_crops(garden):
    """Return a plan that maps every plot to a crop, or None.

    Every gardener gets a crop from their list, and no two touching plots
    grow the same one. When several plans work, any of them will do.
    """
    options = {plot: set(crops) for plot, crops in garden.choices.items()}
    plan = {}
    for part in separate_parts(garden):
        if not fill(garden, set(part), options, plan):
            return None
    return plan
