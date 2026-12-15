"""
LeetCode 1061. Lexicographically Smallest Equivalent String

translated from go/dsa/union_find/smallest_equivalent_string.go
"""


class Solution:
    """
    1061. Lexicographically Smallest Equivalent String

    Input: s1 = "parker", s2 = "morris", baseStr = "parser"
    Output: "makkek"

    Union find over the 26 letters: each pair (s1[i], s2[i]) joins two
    letters' classes, and union makes the smaller root the root, so find
    returns the smallest letter in a class. Map each letter of baseStr
    through find.

    Time: O(n + m), n = len(s1), m = len(baseStr)
    Space: O(1), 26 letters
    translated from go/dsa/union_find/smallest_equivalent_string.go
    """

    def smallestEquivalentString(self, s1: str, s2: str, baseStr: str) -> str:
        # parent[ch] = representative character of ch's equivalence class
        parent = list(range(26))

        # find returns the lexicographically smallest char in ch's class
        def find(ch: int) -> int:
            if parent[ch] != ch:
                parent[ch] = find(parent[ch])  # path compression
            return parent[ch]

        # union merges two equivalence classes, smaller char becomes root
        for a, b in zip(s1, s2):
            root1, root2 = find(ord(a) - ord("a")), find(ord(b) - ord("a"))
            smaller = min(root1, root2)
            parent[root1] = parent[root2] = smaller

        # replace each char in baseStr with smallest equivalent char
        return "".join(chr(find(ord(ch) - ord("a")) + ord("a")) for ch in baseStr)
