"""The plots of a garden, what may grow there, and which plots touch."""


class Garden:
    def __init__(self):
        self.choices = {}  # plot -> crops its gardener is happy to grow
        self.neighbours = {}  # plot -> plots that touch it

    def add_plot(self, plot, crops):
        self.choices[plot] = list(crops)
        self.neighbours[plot] = set()

    def connect(self, first, second):
        self.neighbours[first].add(second)
        self.neighbours[second].add(first)

    def rule_out(self, plot, crop):
        """The gardener of a plot no longer wants to grow a crop."""
        if crop in self.choices[plot]:
            self.choices[plot].remove(crop)


def load_garden(path):
    """Read plots ("a1: beans, kale" or "a2: as a1"), then touching pairs."""
    garden = Garden()
    with open(path) as source:
        for line in source:
            if ":" in line:
                plot, crops = line.strip().split(": ")
                if crops.startswith("as "):
                    garden.add_plot(plot, garden.choices[crops[3:]])
                else:
                    garden.add_plot(plot, crops.split(", "))
            elif "-" in line:
                garden.connect(*line.strip().split(" - "))
    return garden
