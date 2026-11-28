class Solution:
    """
    79. Word Search

    Given an m x n grid of characters board and a string word, return true if word exists in the grid.

    Time: O(m * n * 3^L) Space: O(m * n) visited, O(L) call stack
    translated from go/dsa/backtracking/word_search.go
    """
    def exist(self, board: list[list[str]], word: str) -> bool:
        m, n = len(board), len(board[0])
        visited = [[False] * n for _ in range(m)]
        dirs = ((0, 1), (1, 0), (0, -1), (-1, 0))

        def dfs(row: int, col: int, pos: int) -> bool:
            if pos == len(word):
                return True
            if row < 0 or row >= m or col < 0 or col >= n:
                return False
            if visited[row][col] or board[row][col] != word[pos]:
                return False

            visited[row][col] = True
            found = any(dfs(row + dr, col + dc, pos + 1) for dr, dc in dirs)
            visited[row][col] = False
            return found

        return any(dfs(i, j, 0) for i in range(m) for j in range(n))

    # mark a cell as visited by overwriting it in place, then restore it:
    # no visited matrix, so O(L) space for the call stack only
    def existClaude(self, board: list[list[str]], word: str) -> bool:
        m, n = len(board), len(board[0])
        dirs = ((0, 1), (1, 0), (0, -1), (-1, 0))

        def backtrack(row: int, col: int, pos: int) -> bool:
            if pos == len(word):
                return True
            if row < 0 or row >= m or col < 0 or col >= n:
                return False
            if board[row][col] != word[pos]:  # also rejects a visited '#'
                return False

            temp = board[row][col]
            board[row][col] = '#'
            found = any(backtrack(row + dr, col + dc, pos + 1) for dr, dc in dirs)
            board[row][col] = temp  # restore for other paths, and for the caller
            return found

        return any(backtrack(row, col, 0) for row in range(m) for col in range(n))

    """
    212. Word Search II

    Backtracking w/ Trie

    The trie is nested dicts, one per node, keyed by letter. A node that ends
    a word stores the word itself under WORD, so the DFS never rebuilds the
    prefix. A found word is removed from the trie (no duplicates), and a node
    left empty is deleted from its parent, so later searches skip dead branches.
    translated from go/dsa/backtracking/word_search.go
    """

    WORD = "$"  # not a letter, so it never collides with a child key

    def findWords(self, board: list[list[str]], words: list[str]) -> list[str]:
        trie: dict = {}
        for word in words:
            node = trie
            for ch in word:
                node = node.setdefault(ch, {})
            node[self.WORD] = word  # store word at terminal node

        m, n = len(board), len(board[0])
        res: list[str] = []

        def backtrack(row: int, col: int, parent: dict) -> None:
            if row < 0 or row >= m or col < 0 or col >= n:
                return
            ch = board[row][col]
            node = parent.get(ch)  # single trie lookup; '#' is never a key
            if node is None:
                return  # prefix not in trie — prune this path

            if self.WORD in node:  # word found — take it out to prevent duplicates
                res.append(node.pop(self.WORD))

            board[row][col] = "#"  # mark visited via board modification
            for dr, dc in ((0, 1), (1, 0), (0, -1), (-1, 0)):
                backtrack(row + dr, col + dc, node)
            board[row][col] = ch  # restore cell

            if not node:  # prune dead trie branch
                del parent[ch]

        for row in range(m):
            for col in range(n):
                backtrack(row, col, trie)
        return res

    # naive approach: DFS every path from every cell, building the prefix as a
    # string, and check each one against a set of the words. No trie means no
    # pruning, so it explores every path on the board.
    def findWordsNaive(self, board: list[list[str]], words: list[str]) -> list[str]:
        word_set = set(words)
        m, n = len(board), len(board[0])
        result: list[str] = []

        def dfs(row: int, col: int, prefix: str) -> None:
            if board[row][col] == ".":
                return
            current = prefix + board[row][col]
            if current in word_set:
                result.append(current)
                word_set.remove(current)

            original = board[row][col]
            board[row][col] = "."
            for dr, dc in ((-1, 0), (0, -1), (1, 0), (0, 1)):
                r, c = row + dr, col + dc
                if 0 <= r < m and 0 <= c < n:
                    dfs(r, c, current)
            board[row][col] = original

        for row in range(m):
            for col in range(n):
                dfs(row, col, "")
        return result
