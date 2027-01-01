"""Checks how vans are loaded, and will plan it."""


def weight_of(van):
    return sum(box.weight for box in van)


def is_safe(vans, capacity):
    """True when no van carries more than its capacity."""
    return all(weight_of(van) < capacity for van in vans)


def load_vans(boxes, capacity):
    """Put every box into a van, using as few vans as possible.

    Return a list of vans, each a list of boxes. The order of the vans and
    of the boxes in them doesn't matter. No box weighs more than a van can
    carry.
    """
    raise NotImplementedError("not written yet")
