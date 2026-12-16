"""Prefix trees: one node per prefix, children keyed by the next letter, so
every operation costs the key's length, not the number of keys. A binary
trie over bits answers XOR queries the same way.

Nodes use __slots__ and a dict of children: lighter than a 26-list for
sparse tries. Lines marked SLOT change from problem to problem.
"""

from __future__ import annotations


class TrieNode:
    __slots__ = ("children", "end", "pass_count")

    def __init__(self) -> None:
        self.children: dict[str, TrieNode] = {}
        self.end = False  # a word ends here
        self.pass_count = 0  # words inserted through this node


class Trie:
    """Insert, search, prefix queries and '.' wildcards. 208, 211, 1804.

    >>> t = Trie()
    >>> for w in ["apple", "app", "apply", "bat"]:
    ...     t.insert(w)
    >>> t.search("app"), t.search("ap"), t.starts_with("ap"), t.starts_with("c")
    (True, False, True, False)
    >>> t.count_prefix("app"), t.count_prefix("b"), t.count_prefix(""), t.count_prefix("x")
    (3, 1, 4, 0)
    >>> t.match("app.e"), t.match(".a."), t.match("a...")
    (True, True, False)
    """

    def __init__(self) -> None:
        self.root = TrieNode()

    def insert(self, word: str) -> None:
        node = self.root
        node.pass_count += 1
        for ch in word:
            node = node.children.setdefault(ch, TrieNode())
            node.pass_count += 1
        node.end = True

    def _find(self, prefix: str) -> TrieNode | None:
        node = self.root
        for ch in prefix:
            if (node := node.children.get(ch)) is None:
                return None
        return node

    def search(self, word: str) -> bool:
        node = self._find(word)
        return node is not None and node.end

    def starts_with(self, prefix: str) -> bool:
        return self._find(prefix) is not None

    def count_prefix(self, prefix: str) -> int:
        node = self._find(prefix)
        return node.pass_count if node else 0

    def match(self, pattern: str) -> bool:
        """'.' matches any one letter; it tries every child."""

        def go(node: TrieNode, i: int) -> bool:
            if i == len(pattern):
                return node.end
            if pattern[i] != ".":  # SLOT: what a wildcard may match
                child = node.children.get(pattern[i])
                return child is not None and go(child, i + 1)
            return any(go(child, i + 1) for child in node.children.values())

        return go(self.root, 0)


def find_words(board: list[list[str]], words: list[str]) -> list[str]:
    """Words traceable on the board; one trie, one DFS per cell. 212.

    >>> board = [list("oaan"), list("etae"), list("ihkr"), list("iflv")]
    >>> sorted(find_words(board, ["oath", "pea", "eat", "rain"]))
    ['eat', 'oath']
    >>> find_words([list("ab"), list("cd")], ["abcb"])
    []
    """
    root: dict = {}
    for w in words:
        node = root
        for ch in w:
            node = node.setdefault(ch, {})
        node["$"] = w  # "$" holds the word ending here
    rows, cols = len(board), len(board[0])
    found: list[str] = []

    def dfs(r: int, c: int, parent: dict) -> None:
        ch = board[r][c]
        node = parent.get(ch)
        if node is None:
            return  # no word continues this way
        if "$" in node:
            found.append(node.pop("$"))  # report once
        board[r][c] = "#"  # in use on this path
        for nr, nc in ((r, c + 1), (r + 1, c), (r, c - 1), (r - 1, c)):
            if 0 <= nr < rows and 0 <= nc < cols and board[nr][nc] != "#":
                dfs(nr, nc, node)
        board[r][c] = ch

    for r in range(rows):
        for c in range(cols):
            dfs(r, c, root)
    return found


def find_maximum_xor(nums: list[int]) -> int:
    """Largest a ^ b: a binary trie, taking the opposite bit when it exists. 421, 1707.

    >>> find_maximum_xor([3, 10, 5, 25, 2, 8])
    28
    >>> find_maximum_xor([14, 70, 53, 83, 49, 91, 36, 80, 92, 51, 66, 70])
    127
    """
    high = max(nums).bit_length() - 1  # SLOT: the top bit index
    root: list = [None, None]
    best = 0
    for x in nums:
        node = root
        for b in range(high, -1, -1):
            bit = x >> b & 1
            if node[bit] is None:
                node[bit] = [None, None]
            node = node[bit]
        node, cur = root, 0
        for b in range(high, -1, -1):
            bit = x >> b & 1
            if node[bit ^ 1] is not None:
                cur |= 1 << b
                node = node[bit ^ 1]
            else:
                node = node[bit]
        best = max(best, cur)
    return best
