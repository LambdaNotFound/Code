"""Prints the small log next to its corrections."""

from checklist import load_lines
from correct import correct_log


def main():
    names = load_lines("data/small_checklist.txt")
    entries = load_lines("data/small_log.txt")
    for entry, name in zip(entries, correct_log(entries, names)):
        print(f"{entry:15} {name}")


if __name__ == "__main__":
    main()
