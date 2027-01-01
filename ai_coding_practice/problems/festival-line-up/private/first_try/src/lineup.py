"""Checks a line-up, and will choose one."""


def is_playable(lineup):
    """True when no musician is in two acts of the line-up."""
    busy = frozenset()
    for act in lineup:
        if act.members & busy:
            return False
        busy |= act.members
    return True


def total_fans(lineup):
    return sum(act.fans for act in lineup)


def best_lineup(acts):
    """Choose the playable line-up that brings the most fans.

    Return its acts in the order they applied. When two line-ups bring the
    same number of fans, either one will do.
    """

    def choose(index, busy):
        if index == len(acts):
            return 0, []
        fans, lineup = choose(index + 1, busy)
        act = acts[index]
        if not act.members & busy:
            with_act, rest = choose(index + 1, busy | act.members)
            if with_act + act.fans > fans:
                return with_act + act.fans, [act] + rest
        return fans, lineup

    return choose(0, frozenset())[1]
