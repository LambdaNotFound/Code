"""Plays the small games, the computer against itself."""

from board import moves, play
from player import winning_move


def main():
    with open("data/games.txt") as source:
        for line in source:
            board = [int(length) for length in line.split()]
            while board:
                move = winning_move(board) or moves(board)[0]
                print(f"{board} -> row {move[0]}, skip {move[1]}, take {move[2]}")
                board = play(board, move)
            print()


if __name__ == "__main__":
    main()
