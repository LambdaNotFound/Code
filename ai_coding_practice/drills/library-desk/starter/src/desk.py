"""Runs the events of a day at the desk."""

from library import Library


def run_day(path):
    """The first line lists the books. The others are events, in order."""
    with open(path) as source:
        titles, *events = [line.split() for line in source]
    library = Library(titles)
    for event in events:
        if event[0] == "lend":
            library.lend(event[1], event[2])
        else:
            library.take_back(event[1])
    return library
