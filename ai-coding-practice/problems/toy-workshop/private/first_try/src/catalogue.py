"""Reads the workshop's catalogue."""


def load_catalogue(path):
    """Map each thing that is built here to the parts it needs.

    A line looks like "cart: 1 box, 4 wheel". A part may be listed twice in
    one line; the numbers then add up. Anything without a line is bought.
    """
    catalogue = {}
    with open(path) as source:
        for line in source:
            toy, parts = line.split(":")
            needs = {}
            for entry in parts.split(","):
                number, part = entry.split()
                needs[part] = needs.get(part, 0) + int(number)
            catalogue[toy.strip()] = needs
    return catalogue
