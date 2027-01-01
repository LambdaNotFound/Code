"""Prints the line-up for the small sheet."""

from acts import load_acts
from lineup import best_lineup, total_fans


def main():
    acts = load_acts("data/small_sheet.txt")
    print(f"{len(acts)} acts applied")
    lineup = best_lineup(acts)
    for act in lineup:
        print(f"  {act.name} ({act.fans} fans)")
    print(f"{total_fans(lineup)} fans in total")


if __name__ == "__main__":
    main()
