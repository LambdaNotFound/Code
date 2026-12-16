"""Backtracking (choose / explore / un-choose): subsets, permutations,
combination sums, grid word search, and constraint placement (N-Queens).

Lines marked SLOT change from problem to problem. Depth is at most the input
size here, so recursion stays far below Python's ~1000-frame limit.
"""


def subsets_with_dup(nums: list[int]) -> list[list[int]]:
    """Every distinct subset; sorts nums in place. 78, 90; 77 (length k).

    >>> subsets_with_dup([2, 1, 2])
    [[], [1], [1, 2], [1, 2, 2], [2], [2, 2]]
    """
    nums.sort()
    res: list[list[int]] = []
    path: list[int] = []

    def dfs(start: int) -> None:
        res.append(path[:])  # SLOT: when to record
        for i in range(start, len(nums)):
            if i > start and nums[i] == nums[i - 1]:
                continue  # same value at the same depth: a duplicate branch
            path.append(nums[i])  # choose
            dfs(i + 1)  # explore
            path.pop()  # un-choose

    dfs(0)
    return res


def permute_unique(nums: list[int]) -> list[list[int]]:
    """Every distinct ordering; sorts nums in place. 46, 47.

    A duplicate goes on only after its left twin, fixing their order.

    >>> permute_unique([1, 2, 1])
    [[1, 1, 2], [1, 2, 1], [2, 1, 1]]
    """
    nums.sort()
    res: list[list[int]] = []
    path: list[int] = []
    used = [False] * len(nums)

    def dfs() -> None:
        if len(path) == len(nums):  # SLOT: is the path complete?
            res.append(path[:])
            return
        for i, v in enumerate(nums):
            if used[i] or (i > 0 and nums[i] == nums[i - 1] and not used[i - 1]):
                continue
            used[i] = True
            path.append(v)
            dfs()
            path.pop()
            used[i] = False

    dfs()
    return res


def combination_sum(candidates: list[int], target: int) -> list[list[int]]:
    """Combinations summing to target, each candidate reusable. 39, 40.

    >>> combination_sum([2, 3, 6, 7], 7)
    [[2, 2, 3], [7]]
    """
    candidates.sort()
    res: list[list[int]] = []
    path: list[int] = []

    def dfs(start: int, remain: int) -> None:
        if remain == 0:
            res.append(path[:])
            return
        for i in range(start, len(candidates)):
            if candidates[i] > remain:
                break  # SLOT: prune; sorted, so every later one is too big
            path.append(candidates[i])
            dfs(i, remain - candidates[i])  # SLOT: i reuses, i + 1 doesn't
            path.pop()

    dfs(0, target)
    return res


def exist(board: list[list[str]], word: str) -> bool:
    """Whether word traces edge-adjacent cells without reuse. 79, 212.

    >>> board = [list("ABCE"), list("SFCS"), list("ADEE")]
    >>> exist(board, "ABCCED"), exist(board, "SEE"), exist(board, "ABCB")
    (True, True, False)
    """
    rows, cols = len(board), len(board[0])

    def dfs(r: int, c: int, i: int) -> bool:
        if i == len(word):
            return True
        if not (0 <= r < rows and 0 <= c < cols) or board[r][c] != word[i]:
            return False
        saved, board[r][c] = board[r][c], "#"  # choose: mark visited
        found = any(dfs(r + dr, c + dc, i + 1) for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        board[r][c] = saved  # un-choose
        return found

    return any(dfs(r, c, 0) for r in range(rows) for c in range(cols))


def total_n_queens(n: int) -> int:
    """Count placements of n non-attacking queens. 51, 52; 37 (Sudoku).

    >>> total_n_queens(4), total_n_queens(8)
    (2, 92)
    """
    cols: set[int] = set()
    diag: set[int] = set()  # r + c
    anti: set[int] = set()  # r - c

    def place(r: int) -> int:
        if r == n:
            return 1  # SLOT: 51 records the board here
        count = 0
        for c in range(n):
            if c in cols or r + c in diag or r - c in anti:
                continue
            cols.add(c)
            diag.add(r + c)
            anti.add(r - c)
            count += place(r + 1)
            cols.remove(c)
            diag.remove(r + c)
            anti.remove(r - c)
        return count

    return place(0)
