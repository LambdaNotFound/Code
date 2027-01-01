"""Prints the order for three carts from the small catalogue."""

from catalogue import load_catalogue
from orders import shopping_list


def main():
    catalogue = load_catalogue("data/small_catalogue.txt")
    for part, number in sorted(shopping_list(catalogue, "cart", 3).items()):
        print(f"{number:4} {part}")


if __name__ == "__main__":
    main()
