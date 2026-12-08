"""
LeetCode math problems: egg drop with 2 eggs, points inside circles

translated from go/dsa/math/math.go
"""

from bisect import bisect_left, bisect_right
from itertools import count


class Solution:
    """
    1884. Egg Drop With 2 Eggs and N Floors

    With t drops to spend, drop egg 1 from floor t. If it breaks, egg 2 walks
    floors 1 to t-1 one at a time, using the t-1 drops left. If it survives,
    t-1 drops remain for the floors above, so egg 1 next goes t-1 floors higher,
    then t-2, and so on. So t drops cover t + (t-1) + ... + 1 = t(t+1)/2 floors,
    and the answer is the least t with t(t+1)/2 >= n.

    Time: O(√n)
    Space: O(1)
    translated from go/dsa/math/math.go
    """

    def twoEggDrop(self, n: int) -> int:
        return next(t for t in count(1) if t * (t + 1) // 2 >= n)

    """
    1828. Queries on Number of Points Inside a Circle

    Check every point against every circle. Point (px, py) is inside circle
    (cx, cy, r) when (px-cx)² + (py-cy)² <= r²: comparing squares keeps the math
    in integers with no sqrt, and "<=" counts points on the boundary. True
    counts as 1, so sum() over the comparisons counts the points.

    Time: O(p × q), p points and q circles
    Space: O(q) for the answer
    translated from go/dsa/math/math.go
    """

    def countPoints(self, points: list[list[int]], queries: list[list[int]]) -> list[int]:
        return [
            sum((px - cx) ** 2 + (py - cy) ** 2 <= r * r for px, py in points)
            for cx, cy, r in queries
        ]

    # countPointsSorted, the follow-up, answers each query in better than
    # O(p): sort the points by x once. A circle only reaches points with x in
    # [cx-r, cx+r], and bisect finds that strip in the list of sorted x's, so
    # each circle checks only the points in it. It helps when the points spread
    # out along x; when every point falls in the strip, a query still costs O(p).
    # Time: O(p log p) to sort, then O(log p + points in the strip) per circle
    # Space: O(p) for the sorted copy
    def countPointsSorted(self, points: list[list[int]], queries: list[list[int]]) -> list[int]:
        by_x = sorted(points)
        xs = [x for x, _ in by_x]
        answer = []
        for cx, cy, r in queries:
            strip = by_x[bisect_left(xs, cx - r):bisect_right(xs, cx + r)]
            answer.append(sum((px - cx) ** 2 + (py - cy) ** 2 <= r * r for px, py in strip))
        return answer
