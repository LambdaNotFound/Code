"""Prints who has each book after the morning, and who waits."""

from desk import run_day


def main():
    library = run_day("data/morning.txt")
    for title, member in library.holder.items():
        print(f"{title}: {', '.join([member or 'nobody', *library.queues[title]])}")


if __name__ == "__main__":
    main()
