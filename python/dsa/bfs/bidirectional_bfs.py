"""
Bidirectional BFS

1. TWO FRONTIERS    — the newest level of each search
2. EXPAND SMALLER   — keeps the search balanced, prevents explosion
3. MEETING CHECK    — stop when the new level touches the other frontier

Go keeps the distance to every visited node and adds the two sides when they
meet. Both searches here advance a whole level at a time, so the number of
levels expanded is already the distance, and sets are enough. The first meeting
is always on the other side's newest level: an older one would have met sooner.

translated from go/dsa/bfs/bidirectional_bfs.go
"""

from string import ascii_lowercase


class Solution:
    """
    127. Word Ladder

    Bidirectional BFS. Unvisited words stay in one shared set: a word both
    sides could reach ends the search, so they never compete for one.

    Time: O(N * 26 * L^2) Space: O(N * L), but usually far fewer words visited
    than one-way BFS
    translated from go/dsa/bfs/bidirectional_bfs.go
    """

    def ladderLengthBidirectionalBFS(
        self, beginWord: str, endWord: str, wordList: list[str]
    ) -> int:
        words = set(wordList)
        if endWord not in words:
            return 0

        front, back = {beginWord}, {endWord}
        words -= front | back
        length = 1
        while front and back:
            if len(front) > len(back):
                front, back = back, front

            length += 1
            reached = {
                word[:i] + ch + word[i + 1:]
                for word in front
                for i in range(len(word))
                for ch in ascii_lowercase
            }
            if not reached.isdisjoint(back):
                return length
            front = reached & words
            words -= front
        return 0

    """
    1197. Minimum Knight Moves

    Bidirectional BFS on an infinite board. Each side needs its own visited
    set here. A knight can reach every square, so the search always ends.

    Time: O(d^2) Space: O(d^2), where d is the answer
    translated from go/dsa/bfs/bidirectional_bfs.go
    """

    def minKnightMoves(self, x: int, y: int) -> int:
        moves = (
            (1, 2), (2, 1), (-1, 2), (-2, 1),
            (1, -2), (2, -1), (-1, -2), (-2, -1),
        )
        if x == 0 and y == 0:
            return 0

        # knight moves are symmetric, so use the target in the first quadrant
        front, back = {(0, 0)}, {(abs(x), abs(y))}
        seen_front, seen_back = set(front), set(back)
        steps = 0
        while True:
            if len(front) > len(back):
                front, back = back, front
                seen_front, seen_back = seen_back, seen_front

            steps += 1
            front = {(a + da, b + db) for a, b in front for da, db in moves} - seen_front
            if not front.isdisjoint(back):
                return steps
            seen_front |= front
