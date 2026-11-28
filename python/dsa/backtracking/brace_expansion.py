from itertools import product


class Solution:
    """
    1087. Brace Expansion

    If s = "a{b,c}", the first position must be 'a',
        but the second position can be either 'b' or 'c'. This produces the words ["ab", "ac"]
    If s = "{a,b}c{d,e}", you can form: ["acd", "ace", "bcd", "bce"]

    Parse s into one sorted list of options per position, then backtrack over
    the positions. Every word has the same length and each position's options
    are sorted, so the words come out in lexicographic order with no final sort.
    Time: O(P × k) for P words of length k, Space: O(P × k)
    translated from go/dsa/backtracking/brace_expansion.go
    """

    def expand(self, s: str) -> list[str]:
        candidates = self._parse(s)
        res: list[str] = []
        word: list[str] = []

        def backtrack(pos: int) -> None:
            if pos == len(candidates):
                res.append("".join(word))
                return
            for option in candidates[pos]:
                word.append(option)
                backtrack(pos + 1)
                word.pop()

        backtrack(0)
        return res

    # itertools.product alternative: product(*candidates) walks the same
    # positions in the same order the backtracking does, so with each
    # position's options sorted it yields the words already in order.
    def expandProduct(self, s: str) -> list[str]:
        return ["".join(word) for word in product(*self._parse(s))]

    @staticmethod
    def _parse(s: str) -> list[list[str]]:
        """One sorted list of options per position: "{b,a}c" → [["a", "b"], ["c"]]."""
        candidates = []
        i = 0
        while i < len(s):
            if s[i] == "{":
                close = s.index("}", i)
                candidates.append(sorted(s[i + 1:close].split(",")))
                i = close + 1
            else:
                candidates.append([s[i]])
                i += 1
        return candidates
