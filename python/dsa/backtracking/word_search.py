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
