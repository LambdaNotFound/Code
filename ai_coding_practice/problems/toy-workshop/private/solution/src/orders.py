"""Answers questions about what a toy is made of."""


def contains(catalogue, toy, part):
    """True when the part is in the toy, directly or inside another part."""
    needs = catalogue.get(toy, {})
    return part in needs or any(contains(catalogue, inner, part) for inner in needs)


def build_order(catalogue, toy):
    """Everything the toy is made of, each thing before its own parts."""
    done, order = set(), []
    waiting = [(toy, False)]
    while waiting:
        thing, parts_done = waiting.pop()
        if parts_done:
            order.append(thing)
        elif thing not in done:
            done.add(thing)
            waiting.append((thing, True))
            waiting.extend((part, False) for part in catalogue.get(thing, {}))
    return order[::-1]


def shopping_list(catalogue, toy, count):
    """Map each bought part to the number needed to build count toys.

    List only parts that are needed. No toy contains itself. A toy that is
    bought, not built, is its own shopping list.
    """
    needed = {toy: count}
    bought = {}
    for thing in build_order(catalogue, toy):
        if thing not in catalogue:
            bought[thing] = needed[thing]
            continue
        for part, number in catalogue[thing].items():
            needed[part] = needed.get(part, 0) + number * needed[thing]
    return bought
