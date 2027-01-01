"""Reference solution. Spoilers: read it after the debrief."""

from functools import lru_cache


def is_playable(lineup):
    busy = set()
    for act in lineup:
        if act.members & busy:
            return False
        busy |= act.members
    return True


def total_fans(lineup):
    return sum(act.fans for act in lineup)


def groups(acts):
    """Split act indexes into groups that share no musician with each other."""
    group_of = {}
    for index, act in enumerate(acts):
        merged = [index]
        for group in {id(group_of[m]): group_of[m] for m in act.members if m in group_of}.values():
            merged += group
        for member in {m for i in merged for m in acts[i].members}:
            group_of[member] = merged
    return list({id(group): sorted(group) for group in group_of.values()}.values())


def best_in_group(acts, indexes):
    """Settle one musician at a time; the state is who is still free."""
    playing = {}
    for index in indexes:
        for member in acts[index].members:
            playing[member] = playing.get(member, 0) + 1
    bit = {m: 1 << i for i, m in enumerate(sorted(playing, key=playing.get))}
    mask_of = {i: sum(bit[m] for m in acts[i].members) for i in indexes}
    cheapest = {}
    for index in indexes:  # of acts with the same members, only the biggest matters
        mask = mask_of[index]
        if mask not in cheapest or acts[index].fans > acts[cheapest[mask]].fans:
            cheapest[mask] = index
    by_lowest = {}
    for mask, index in cheapest.items():
        by_lowest.setdefault(mask & -mask, []).append((mask, index))

    @lru_cache(maxsize=None)
    def best(free):
        if not free:
            return 0, ()
        lowest = free & -free
        answer = best(free ^ lowest)
        for mask, index in by_lowest.get(lowest, ()):
            if mask & free == mask:
                fans, chosen = best(free ^ mask)
                if fans + acts[index].fans > answer[0]:
                    answer = fans + acts[index].fans, chosen + (index,)
        return answer

    return best((1 << len(bit)) - 1)[1]


def best_lineup(acts):
    chosen = [i for i, act in enumerate(acts) if not act.members]
    for indexes in groups(acts):
        chosen += best_in_group(acts, indexes)
    return [acts[i] for i in sorted(chosen)]
