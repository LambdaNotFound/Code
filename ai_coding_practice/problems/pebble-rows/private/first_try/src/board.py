"""The rules of the game.

A board is a list with the length of each row. A move is (row, skip, take):
in that row, leave the first skip pebbles and take the next one or two.
"""


def moves(board):
    """Every move the next player can make."""
    found = []
    for row, length in enumerate(board):
        for take in (1, 2):
            for skip in range(length - take + 1):
                found.append((row, skip, take))
    return found


def play(board, move):
    """The board after a move. Empty rows disappear."""
    row, skip, take = move
    left, right = skip, board[row] - skip - take
    rows = board[:row] + [left, right] + board[row + 1 :]
    return [length for length in rows if length > 0]
