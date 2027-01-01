"""Prints the small message with its spaces back."""

from message import split_message
from words import load_message, load_words


def main():
    words = load_words("data/small_words.txt")
    message = load_message("data/small_message.txt")
    print(" ".join(split_message(message, words)))


if __name__ == "__main__":
    main()
