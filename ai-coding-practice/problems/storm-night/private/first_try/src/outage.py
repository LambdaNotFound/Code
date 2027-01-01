"""Works out which houses have power."""

STATION = "h0"


def powered(cables):
    """The set of houses with power, the station included."""
    links = {}
    for first, second in cables:
        links.setdefault(first, []).append(second)
        links.setdefault(second, []).append(first)
    reached = {STATION}
    waiting = [STATION]
    while waiting:
        house = waiting.pop()
        for other in links.get(house, []):
            if other not in reached:
                reached.add(other)
                waiting.append(other)
    return reached


def after_each_cut(cables, cuts):
    """Return how many houses have power after each report, in order.

    The station counts as a house. Every report names a cable from cables.
    The same cut may be reported more than once; the later reports change
    nothing, but still get a number.
    """
    standing = set(cables)
    counts = []
    for cut in cuts:
        standing.discard(cut)
        counts.append(len(powered(standing)))
    return counts
