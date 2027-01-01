"""Prints the small storm, report by report."""

from cables import load_cables
from outage import after_each_cut, powered


def main():
    cables = load_cables("data/small_district.txt")
    cuts = load_cables("data/small_storm.txt")
    print(f"Before the storm: {len(powered(cables))} houses")
    for cut, count in zip(cuts, after_each_cut(cables, cuts)):
        print(f"{' - '.join(cut):10} {count} houses")


if __name__ == "__main__":
    main()
