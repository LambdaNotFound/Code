"""Checks a line-up, and will choose one."""


def is_playable(lineup):
    """True when no musician is in two acts of the line-up."""
    busy = frozenset()
    for act in lineup:
        if act.members & busy:
            return False
        busy = act.members
    return True


def total_fans(lineup):
    return sum(act.fans for act in lineup)


def best_lineup(acts):
    """Choose the playable line-up that brings the most fans.

    Return its acts in the order they applied. When two line-ups bring the
    same number of fans, either one will do.
    """
    raise NotImplementedError("not written yet")
