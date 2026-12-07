"""
LeetCode DP problems: cheapest flights within k stops

translated from go/dsa/dp/find_cheapest_price.go
"""

import math


class Solution:
    """
    787. Cheapest Flights Within K Stops

    Bellman-Ford is essentially DP. At most k stops means at most k+1 flights,
    so k+1 rounds of relaxing every flight, each round reading only the round
    before, so one round never chains two flights. Go keeps every round's row;
    only the previous one is ever read, so here a copy of it is enough.

    Time: O(k × E), E the number of flights
    Space: O(n)
    translated from go/dsa/dp/find_cheapest_price.go
    """

    def findCheapestPrice(self, n: int, flights: list[list[int]], src: int, dst: int, k: int) -> int:
        cost = [math.inf] * n
        cost[src] = 0
        for _ in range(k + 1):
            prev = cost[:]  # relax from the previous round only
            for frm, to, price in flights:
                cost[to] = min(cost[to], prev[frm] + price)
        return -1 if cost[dst] == math.inf else cost[dst]
