"""
LeetCode 838. Push Dominoes, by gaps between pushed dominoes and by forces

translated from go/dsa/two_pointers/push_dominoes.go
"""


class Solution:
    """
    838. Push Dominoes

    You are given a string dominoes representing the initial state where:

    dominoes[i] = 'L', if the ith domino has been pushed to the left,
    dominoes[i] = 'R', if the ith domino has been pushed to the right, and
    dominoes[i] = '.', if the ith domino has not been pushed.
    Return a string representing the final state.

    Between two pushed dominoes, the standing ones in the gap depend only
    on that pair. Padding with "L" in front and "R" behind gives every gap
    a pair, and the padding pushes nothing. 4 cases:
    L...L → all L
    R...R → all R
    L...R → all . (forces push outward, nothing moves)
    R...L → RRR...LLL (forces push inward, meet in middle; an odd gap
    leaves the middle one standing)

    Time: O(n)
    Space: O(n) for the result
    translated from go/dsa/two_pointers/push_dominoes.go
    """

    def pushDominoes(self, dominoes: str) -> str:
        s = "L" + dominoes + "R"
        res = []
        prev = 0
        for curr in range(1, len(s)):
            if s[curr] == ".":
                continue
            span = curr - prev - 1
            if prev > 0:
                res.append(s[prev])
            if s[prev] == s[curr]:
                res.append(s[prev] * span)
            elif s[prev] == "L" and s[curr] == "R":
                res.append("." * span)
            else:  # R...L
                res.append("R" * (span // 2) + "." * (span % 2) + "L" * (span // 2))
            prev = curr
        return "".join(res)

    # pushDominoesForces: a pass from the left gives each domino the force of
    # the nearest R on its left (n at the R, one less per step, cut off by an
    # L), and a pass from the right does the same for L. The stronger force
    # wins, and a tie stays standing.
    # Time: O(n)
    # Space: O(n)
    def pushDominoesForces(self, dominoes: str) -> str:
        n = len(dominoes)
        rforce, lforce = [0] * n, [0] * n

        force = 0
        for i in range(n):
            if dominoes[i] == ".":
                force = max(0, force - 1)
            elif dominoes[i] == "R":
                force = n
            else:
                force = 0
            rforce[i] = force

        force = 0
        for i in range(n - 1, -1, -1):
            if dominoes[i] == ".":
                force = max(0, force - 1)
            elif dominoes[i] == "L":
                force = n
            else:
                force = 0
            lforce[i] = force

        result = []
        for i, ch in enumerate(dominoes):
            if ch != ".":
                result.append(ch)
            elif rforce[i] > lforce[i]:
                result.append("R")
            elif rforce[i] < lforce[i]:
                result.append("L")
            else:
                result.append(".")
        return "".join(result)
