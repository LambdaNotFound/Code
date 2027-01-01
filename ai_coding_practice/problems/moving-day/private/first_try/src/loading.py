"""Checks how vans are loaded, and will plan it."""


def weight_of(van):
    return sum(box.weight for box in van)


def is_safe(vans, capacity):
    """True when no van carries more than its capacity."""
    return all(weight_of(van) <= capacity for van in vans)


def load_into(boxes, capacity, count):
    """Try every van for every box."""
    vans = [[] for _ in range(count)]

    def place(index):
        if index == len(boxes):
            return True
        for van in vans:
            if weight_of(van) + boxes[index].weight <= capacity:
                van.append(boxes[index])
                if place(index + 1):
                    return True
                van.pop()
        return False

    return vans if place(0) else None


def load_vans(boxes, capacity):
    """Put every box into a van, using as few vans as possible.

    Return a list of vans, each a list of boxes. The order of the vans and
    of the boxes in them doesn't matter. No box weighs more than a van can
    carry.
    """
    count = 0
    while True:
        vans = load_into(boxes, capacity, count)
        if vans is not None:
            return vans
        count += 1
