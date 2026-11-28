"""
Backtracking (Recursive approach, DFS to try all possibilities)

   for choice in choices:
       if not_allowed(choice):  # Pruning => mark visited & skip if visited
           continue

       make_choice(choice)
       backtrack(path + choice, updated_choices)
       undo_choice(choice)  # backtrack

translated from go/dsa/backtracking/backtracking.go
"""


class Solution:
    """
    22. Generate Parentheses

    Given n pairs of parentheses, write a function to generate
    all combinations of well-formed parentheses.

    Place '(' while some are left; place ')' only while it would not close
    more than were opened (right < left).
    translated from go/dsa/backtracking/backtracking.go
    """

    def generateParenthesis(self, n: int) -> list[str]:
        result: list[str] = []
        path: list[str] = []

        def dfs(left: int, right: int) -> None:
            if left + right == n * 2:  # base case: all n pairs placed
                result.append("".join(path))
                return

            if left < n:  # place '(' if we still have opening parens left
                path.append("(")
                dfs(left + 1, right)
                path.pop()

            if right < left:  # place ')' only if it won't exceed open count
                path.append(")")
                dfs(left, right + 1)
                path.pop()

        dfs(0, 0)
        return result

    """
    46. Permutations (ordered)

    Input: nums = [1,2,3]
    Output: [[1,2,3],[1,3,2],[2,1,3],[2,3,1],[3,1,2],[3,2,1]]

    itertools.permutations(nums) is the one-liner; this is the search behind it.
    translated from go/dsa/backtracking/backtracking.go
    """

    def permute(self, nums: list[int]) -> list[list[int]]:
        res: list[list[int]] = []
        visited = [False] * len(nums)  # index-based
        path: list[int] = []

        def backtrack() -> None:
            if len(path) == len(nums):
                res.append(path[:])  # copy: path keeps changing
                return

            for i, num in enumerate(nums):
                if visited[i]:
                    continue
                path.append(num)
                visited[i] = True
                backtrack()
                visited[i] = False
                path.pop()

        backtrack()
        return res

    # Fixed-slot alternative: write the choice for position index into a
    # preallocated list instead of appending and popping.
    def permuteClaude(self, nums: list[int]) -> list[list[int]]:
        res: list[list[int]] = []
        permutation = [0] * len(nums)
        visited = [False] * len(nums)

        def backtrack(index: int) -> None:
            if index == len(nums):
                res.append(permutation[:])
                return

            for i, num in enumerate(nums):
                if not visited[i]:
                    visited[i] = True
                    permutation[index] = num
                    backtrack(index + 1)
                    visited[i] = False

        backtrack(0)
        return res

    # Slicing alternative: pass the remaining candidates down as a new list,
    # so there is no visited array and nothing to undo. Each call copies, so
    # it allocates more than the two versions above.
    def permuteWithSliceSpread(self, nums: list[int]) -> list[list[int]]:
        result: list[list[int]] = []

        def backtrack(candidates: list[int], selected: list[int]) -> None:
            if not candidates:
                result.append(selected)
                return
            for i, val in enumerate(candidates):
                backtrack(candidates[:i] + candidates[i + 1:], selected + [val])

        backtrack(nums, [])
        return result

    """
    47. Permutations II

      not visited[i-1] means: "my identical left sibling is NOT currently in the path"
      → that sibling was already used at this position in a previous branch
      → skipping me prevents duplicate permutations

      visited[i-1] means: "my identical left sibling IS currently in the path"
      → sibling is at a DIFFERENT position than me
      → picking me here creates a genuinely different permutation
    translated from go/dsa/backtracking/backtracking.go
    """

    def permuteUnique(self, nums: list[int]) -> list[list[int]]:
        nums = sorted(nums)  # duplicates must be adjacent; sorted() leaves the caller's list alone
        res: list[list[int]] = []
        visited = [False] * len(nums)
        path: list[int] = []

        def backtrack() -> None:
            if len(path) == len(nums):
                res.append(path[:])
                return

            for i, num in enumerate(nums):
                if visited[i]:
                    continue
                if i > 0 and num == nums[i - 1] and not visited[i - 1]:
                    continue
                path.append(num)
                visited[i] = True
                backtrack()
                visited[i] = False
                path.pop()

        backtrack()
        return res

    """
    77. Combinations (not ordered)

    Each level picks a number larger than the last, so every combination
    comes out once, in increasing order.
    translated from go/dsa/backtracking/backtracking.go
    """

    def combine(self, n: int, k: int) -> list[list[int]]:
        res: list[list[int]] = []
        combination = [0] * k

        def backtrack(index: int, num: int) -> None:
            if index == k:
                res.append(combination[:])
                return
            for i in range(num, n + 1):
                combination[index] = i
                backtrack(index + 1, i + 1)

        backtrack(0, 1)
        return res

    # Pruned alternative: stop each loop where too few numbers remain to fill
    # the path to size k. Needing k - len(path) more, the last valid start is
    # n - (k - len(path)) + 1.
    def combineClaude(self, n: int, k: int) -> list[list[int]]:
        res: list[list[int]] = []
        path: list[int] = []

        def backtrack(start: int) -> None:
            if len(path) == k:
                res.append(path[:])
                return
            for i in range(start, n - (k - len(path)) + 2):
                path.append(i)
                backtrack(i + 1)
                path.pop()

        backtrack(1)
        return res

    """
    39. Combination Sum

    Given an array of distinct integers candidates and a target integer target,
    return a list of all unique combinations of candidates where the chosen numbers sum to target.

    Recursing with i (not i + 1) lets a candidate repeat; starting at i keeps
    each combination in one order, so none is produced twice.
    translated from go/dsa/backtracking/backtracking.go
    """

    def combinationSum(self, candidates: list[int], target: int) -> list[list[int]]:
        result: list[list[int]] = []
        selected: list[int] = []

        def backtrack(start: int, remaining: int) -> None:
            if remaining == 0:
                result.append(selected[:])
                return
            for i in range(start, len(candidates)):
                val = candidates[i]
                if val > remaining:
                    continue
                selected.append(val)  # mutate and undo — no list copies needed
                backtrack(i, remaining - val)
                selected.pop()

        backtrack(0, target)
        return result

    """
    78. Subsets

    Record the path at every node of the search, not only at the leaves.
    translated from go/dsa/backtracking/backtracking.go
    """

    def subsets(self, nums: list[int]) -> list[list[int]]:
        res: list[list[int]] = []
        path: list[int] = []

        def backtrack(start: int) -> None:
            res.append(path[:])  # record at every node — not just base case
            for i in range(start, len(nums)):
                path.append(nums[i])  # make choice
                backtrack(i + 1)
                path.pop()  # undo choice

        backtrack(0)
        return res

    """
    90. Subsets II

    Sort so duplicates are adjacent, then skip a value equal to the one just
    tried at the same recursion level.
    translated from go/dsa/backtracking/backtracking.go
    """

    def subsetsWithDup(self, nums: list[int]) -> list[list[int]]:
        nums = sorted(nums)  # must sort first so duplicates are adjacent
        res: list[list[int]] = []
        current: list[int] = []

        def backtrack(start: int) -> None:
            res.append(current[:])
            for i in range(start, len(nums)):
                if i > start and nums[i] == nums[i - 1]:  # same value, same level
                    continue
                current.append(nums[i])
                backtrack(i + 1)
                current.pop()

        backtrack(0)
        return res

    """
    17. Letter Combinations of a Phone Number

    translated from go/dsa/backtracking/backtracking.go
    """

    def letterCombinations(self, digits: str) -> list[str]:
        if not digits:
            return []

        phone = {
            "2": "abc", "3": "def", "4": "ghi", "5": "jkl",
            "6": "mno", "7": "pqrs", "8": "tuv", "9": "wxyz",
        }
        res: list[str] = []
        current: list[str] = []

        def backtrack(pos: int) -> None:
            if pos == len(digits):
                res.append("".join(current))
                return
            for letter in phone[digits[pos]]:
                current.append(letter)
                backtrack(pos + 1)
                current.pop()

        backtrack(0)
        return res

    # String alternative: recurse on the rest of digits and pass the word built
    # so far as an immutable string, so there is nothing to undo. Go's version
    # threads a *[]string; here the closure appends to res directly.
    def letterCombinationsBacktrack(self, digits: str) -> list[str]:
        if not digits:
            return []

        keys = ["", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz"]
        res: list[str] = []

        def helper(rest: str, out: str) -> None:
            if not rest:
                res.append(out)
                return
            for letter in keys[int(rest[0])]:
                helper(rest[1:], out + letter)

        helper(digits, "")
        return res

    """
    1593. Split a String Into the Max Number of Unique Substrings

    Given a string s, return the maximum number of unique substrings that the given string can be split into.

    Try every prefix that is not already used, then recurse on the rest.
    translated from go/dsa/backtracking/backtracking.go
    """

    def maxUniqueSplit(self, s: str) -> int:
        used: set[str] = set()
        res = 0

        def backtrack(start: int) -> None:
            nonlocal res
            if start == len(s):
                res = max(res, len(used))
                return

            # pruning: each remaining char adds at most one more piece, so if
            # even that can't beat res, nothing under this branch can
            if len(used) + len(s) - start <= res:
                return

            for end in range(start + 1, len(s) + 1):
                piece = s[start:end]
                if piece in used:
                    continue
                used.add(piece)
                backtrack(end)
                used.remove(piece)

        backtrack(0)
        return res
