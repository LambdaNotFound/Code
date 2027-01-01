"""Prints the text after all the commands."""

from commands import run_commands


def main():
    print(run_commands("data/commands.txt"))


if __name__ == "__main__":
    main()
