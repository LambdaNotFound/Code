"""Prints the shortest drive on the small map for a few tank sizes."""

from desert import load_desert
from drive import fewest_steps


def main():
    desert = load_desert("data/small_map.txt")
    for tank in (4, 6, 20):
        print(f"Tank of {tank}: {fewest_steps(desert, tank)} steps")


if __name__ == "__main__":
    main()
