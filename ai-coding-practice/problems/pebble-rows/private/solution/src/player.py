"""Chooses moves for the computer."""

from board import moves, play


values = [0]  # the value of a row of each length, for lengths seen so far


def value_of(length):
    """A row's value: the smallest number no single move on it leads to.

    Rows are independent, so the values of a board combine with xor, and a
    board whose values cancel out to 0 is lost for the player to move.
    """
    while len(values) <= length:
        size = len(values)
        reachable = {
            values[skip] ^ values[size - skip - take]
            for take in (1, 2)
            for skip in range(size - take + 1)
        }
        value = 0
        while value in reachable:
            value += 1
        values.append(value)
    return values[length]


def winning_move(board):
    """Return a move after which the other player can't win, or None.

    The other player is assumed to make no mistakes. When several moves win,
    any of them will do. The move is for the board as it was given.
    """
    total = 0
    for length in board:
        total ^= value_of(length)
    if total == 0:
        return None
    for row, skip, take in moves(board):
        after = value_of(skip) ^ value_of(board[row] - skip - take)
        if total ^ value_of(board[row]) ^ after == 0:
            return row, skip, take
    return None
