"""The boxes of one move."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Box:
    name: str
    weight: int  # in units of 100 g, so that weights add up exactly


def load_boxes(path):
    """Read one box per line: name, weight in kg with one decimal."""
    boxes = []
    with open(path) as source:
        for line in source:
            name, kilos = line.split(",")
            boxes.append(Box(name.strip(), round(float(kilos) * 10)))
    return boxes
