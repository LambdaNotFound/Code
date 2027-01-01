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


class Groups:
    """Groups of connected houses. Groups can be joined, never split."""

    def __init__(self):
        self.parent = {}
        self.size = {}

    def find(self, house):
        self.parent.setdefault(house, house)
        while self.parent[house] != house:
            self.parent[house] = self.parent[self.parent[house]]
            house = self.parent[house]
        return house

    def join(self, first, second):
        small, large = self.find(first), self.find(second)
        if small == large:
            return
        if self.size_of(small) > self.size_of(large):
            small, large = large, small
        self.size[large] = self.size_of(large) + self.size_of(small)
        self.parent[small] = large

    def size_of(self, house):
        return self.size.get(self.find(house), 1)


def after_each_cut(cables, cuts):
    """Return how many houses have power after each report, in order.

    The station counts as a house. Every report names a cable from cables.
    The same cut may be reported more than once; the later reports change
    nothing, but still get a number.
    """
    first_report = {}
    for index, cut in enumerate(cuts):
        first_report.setdefault(cut, index)
    groups = Groups()
    for cable in cables:
        if cable not in first_report:
            groups.join(*cable)
    counts = []
    for index in reversed(range(len(cuts))):
        counts.append(groups.size_of(STATION))
        if first_report[cuts[index]] == index:
            groups.join(*cuts[index])
    return counts[::-1]
