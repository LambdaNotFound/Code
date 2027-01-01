"""Prints a loading plan for the small move."""

from boxes import load_boxes
from loading import load_vans, weight_of

CAPACITY = 1000


def main():
    vans = load_vans(load_boxes("data/small_move.txt"), CAPACITY)
    for number, van in enumerate(vans, start=1):
        names = ", ".join(box.name for box in van)
        print(f"Van {number}: {weight_of(van) / 10:.1f} kg: {names}")


if __name__ == "__main__":
    main()
