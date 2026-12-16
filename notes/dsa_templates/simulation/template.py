"""State machines that "simulate the process" problems reduce to: a buffered
reader over a chunked source, an in-place cellular automaton, and movement
by direction vectors. Lines marked SLOT change from problem to problem.
"""

from collections.abc import Callable


class Reader:
    """Reads of any size over a source yielding 4-byte chunks, across calls. 157, 158.

    Leftover bytes stay in the buffer for the next call; dropping them is the
    bug in 158.

    >>> data, pos = "abcdefghij", 0
    >>> def read4(buf4):
    ...     global pos
    ...     chunk = data[pos:pos + 4]
    ...     buf4[:len(chunk)] = chunk
    ...     pos += len(chunk)
    ...     return len(chunk)
    >>> r, buf = Reader(read4), [""] * 16
    >>> [(k := r.read(buf, n), "".join(buf[:k])) for n in (1, 2, 10, 1)]
    [(1, 'a'), (2, 'bc'), (7, 'defghij'), (0, '')]
    """

    def __init__(self, read4: Callable[[list[str]], int]) -> None:
        self._read4 = read4
        self._buf = [""] * 4  # SLOT: chunk size
        self._head = self._size = 0

    def read(self, buf: list[str], n: int) -> int:
        total = 0
        while total < n:
            if self._head == self._size:  # buffer empty: refill
                self._size, self._head = self._read4(self._buf), 0
                if self._size == 0:
                    break  # end of source
            k = min(n - total, self._size - self._head)
            buf[total : total + k] = self._buf[self._head : self._head + k]
            self._head += k
            total += k
        return total


def game_of_life(board: list[list[int]]) -> None:
    """One generation in place: bit 0 = now, bit 1 = next, then shift. 289.

    >>> b = [[0, 1, 0], [0, 0, 1], [1, 1, 1], [0, 0, 0]]
    >>> game_of_life(b)
    >>> b
    [[0, 0, 0], [1, 0, 1], [0, 1, 1], [0, 1, 0]]
    """
    rows, cols = len(board), len(board[0])
    for r in range(rows):
        for c in range(cols):
            live = sum(
                board[nr][nc] & 1
                for nr in range(max(r - 1, 0), min(r + 2, rows))
                for nc in range(max(c - 1, 0), min(c + 2, cols))
                if (nr, nc) != (r, c)
            )
            if live == 3 or (live == 2 and board[r][c] & 1):  # SLOT: the rule
                board[r][c] |= 2
    for row in board:
        row[:] = [v >> 1 for v in row]


def is_robot_bounded(instructions: str) -> bool:
    """Bounded iff back at the origin or not facing north after one pass. 1041, 874.

    >>> is_robot_bounded("GGLLGG"), is_robot_bounded("GG"), is_robot_bounded("GL")
    (True, False, True)
    """
    dirs = ((0, 1), (1, 0), (0, -1), (-1, 0))  # N, E, S, W: clockwise
    x = y = d = 0
    for ch in instructions:
        match ch:  # SLOT: the command set
            case "G":
                x, y = x + dirs[d][0], y + dirs[d][1]
            case "R":
                d = (d + 1) % 4
            case "L":
                d = (d - 1) % 4  # Python's % is never negative
    return (x, y) == (0, 0) or d != 0
