"""Four people use the machine, one after another."""

from machine import Machine
from till import Till


def main():
    machine = Machine(Till({100: 1, 50: 0, 20: 0, 10: 1}), price=70)
    for coins in ([50, 50], [100], [50, 20], [100]):
        ticket, back = machine.buy(coins)
        print(f"paid {coins}: {'ticket' if ticket else 'no ticket'}, coins back {back}")


if __name__ == "__main__":
    main()
