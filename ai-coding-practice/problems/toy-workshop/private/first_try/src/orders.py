"""Answers questions about what a toy is made of."""


def contains(catalogue, toy, part):
    """True when the part is in the toy, directly or inside another part."""
    needs = catalogue.get(toy, {})
    return part in needs or any(contains(catalogue, inner, part) for inner in needs)


def shopping_list(catalogue, toy, count):
    """Map each bought part to the number needed to build count toys.

    List only parts that are needed. No toy contains itself. A toy that is
    bought, not built, is its own shopping list.
    """
    if toy not in catalogue:
        return {toy: count}
    total = {}
    for part, number in catalogue[toy].items():
        for bought, needed in shopping_list(catalogue, part, number * count).items():
            total[bought] = total.get(bought, 0) + needed
    return total
