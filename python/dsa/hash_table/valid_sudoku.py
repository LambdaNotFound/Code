"""
LeetCode hash table problems: valid sudoku

translated from go/dsa/hash_table/valid_sudoku.go
"""


class Solution:
    """
    36. Valid Sudoku

    Each row must contain the digits 1-9 without repetition.
    Each column must contain the digits 1-9 without repetition.
    Each of the nine 3 x 3 sub-boxes of the grid must contain the digits 1-9 without repetition.

    One pass, recording each digit as a row fact, a column fact and a box fact
    in one set; a fact seen before breaks the rules. Go keeps three 9 × 9
    tables of booleans; tagged tuples in a set say the same thing.

    Time: O(1), the board is always 9 × 9
    Space: O(1)
    translated from go/dsa/hash_table/valid_sudoku.go
    """

    def isValidSudoku(self, board: list[list[str]]) -> bool:
        seen = set()
        for i, row in enumerate(board):
            for j, v in enumerate(row):
                if v == ".":
                    continue
                facts = (("row", i, v), ("col", j, v), ("box", i // 3, j // 3, v))
                if any(fact in seen for fact in facts):
                    return False
                seen.update(facts)
        return True
