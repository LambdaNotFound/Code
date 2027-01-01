"""The map of a desert.

S is the start, G the goal, W a well, # a rock and . open sand.
"""


class Desert:
    def __init__(self, rows):
        self.rows = rows
        self.start = self.find("S")
        self.goal = self.find("G")

    def find(self, mark):
        for row, line in enumerate(self.rows):
            if mark in line:
                return row, line.index(mark)
        raise ValueError(f"the map has no {mark}")

    def is_well(self, cell):
        row, column = cell
        return self.rows[row][column] == "W"

    def neighbours(self, cell):
        """The cells one step away that are on the map and not rocks."""
        row, column = cell
        steps = [(row - 1, column), (row + 1, column), (row, column - 1), (row, column + 1)]
        return [(r, c) for r, c in steps if self.is_open(r, c)]

    def is_open(self, row, column):
        on_map = 0 <= row < len(self.rows) and 0 <= column < len(self.rows[0])
        return on_map and self.rows[row][column] != "#"


def load_desert(path):
    with open(path) as source:
        return Desert(source.read().split())
