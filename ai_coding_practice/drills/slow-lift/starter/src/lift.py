"""One lift and the floors it still has to visit."""


class Lift:
    def __init__(self, floor):
        self.floor = floor
        self.direction = 1
        self.calls = set()

    def call(self, floor):
        if floor != self.floor:
            self.calls.add(floor)

    def step(self):
        """Move one floor. Return the floor if the doors open there."""
        if not self.calls:
            return None
        if not any((call - self.floor) * self.direction > 0 for call in self.calls):
            self.direction = -self.direction
        self.floor += self.direction
        if self.floor in self.calls:
            self.calls.remove(self.floor)
            return self.floor
        return None
