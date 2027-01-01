"""Chooses moves for the computer."""

from board import moves, play


def winning_move(board):
    """Return a move after which the other player can't win, or None.

    The other player is assumed to make no mistakes. When several moves win,
    any of them will do. The move is for the board as it was given.
    """
    for move in moves(board):
        if winning_move(play(board, move)) is None:
            return move
    return None
