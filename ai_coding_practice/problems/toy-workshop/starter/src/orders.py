"""Answers questions about what a toy is made of."""


def contains(catalogue, toy, part):
    """True when the part is in the toy, directly or inside another part."""
    needs = catalogue.get(toy, {})
    return part in needs or any(part in catalogue.get(inner, {}) for inner in needs)


def shopping_list(catalogue, toy, count):
    """Map each bought part to the number needed to build count toys.

    List only parts that are needed. No toy contains itself. A toy that is
    bought, not built, is its own shopping list.
    """
    raise NotImplementedError("not written yet")
