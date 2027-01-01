"""Checks how vans are loaded, and will plan it."""


def weight_of(van):
    return sum(box.weight for box in van)


def is_safe(vans, capacity):
    """True when no van carries more than its capacity."""
    return all(weight_of(van) <= capacity for van in vans)


def quick_load(boxes, capacity):
    """Heaviest first, each into the first van with room."""
    vans, loads = [], []
    for box in sorted(boxes, key=lambda box: -box.weight):
        for index, load in enumerate(loads):
            if load + box.weight <= capacity:
                break
        else:
            index = len(vans)
            vans.append([])
            loads.append(0)
        vans[index].append(box)
        loads[index] += box.weight
    return vans


def fit_into(boxes, capacity, count):
    """Load the boxes into exactly count vans, or return None."""
    boxes = sorted(boxes, key=lambda box: -box.weight)
    vans, loads = [[] for _ in range(count)], [0] * count
    spare = count * capacity - sum(box.weight for box in boxes)
    smallest = boxes[-1].weight
    failed = set()

    def place(index, wasted):
        if index == len(boxes):
            return True
        state = (index, tuple(sorted(loads)))
        if state in failed:
            return False
        tried = set()
        for van in range(count):
            room = capacity - loads[van] - boxes[index].weight
            if room < 0 or loads[van] in tried:
                continue
            tried.add(loads[van])
            lost = room if room < smallest else 0
            if wasted + lost > spare:
                continue
            vans[van].append(boxes[index])
            loads[van] += boxes[index].weight
            if place(index + 1, wasted + lost):
                return True
            vans[van].pop()
            loads[van] -= boxes[index].weight
        failed.add(state)
        return False

    return vans if place(0, 0) else None


def load_vans(boxes, capacity):
    """Put every box into a van, using as few vans as possible.

    Return a list of vans, each a list of boxes. The order of the vans and
    of the boxes in them doesn't matter. No box weighs more than a van can
    carry.
    """
    if not boxes:
        return []
    vans = quick_load(boxes, capacity)
    fewest = -(-sum(box.weight for box in boxes) // capacity)
    for count in range(fewest, len(vans)):
        better = fit_into(boxes, capacity, count)
        if better:
            return better
    return vans
