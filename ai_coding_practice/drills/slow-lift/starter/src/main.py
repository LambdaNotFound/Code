"""Prints when and where the doors open."""

from building import run_lift
from lift import Lift


def main():
    calls = {0: 5, 1: 1, 2: 4, 3: 3}
    print(run_lift(Lift(floor=2), calls, seconds=10))


if __name__ == "__main__":
    main()
