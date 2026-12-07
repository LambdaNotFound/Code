"""
Rod cutting; not a LeetCode problem

translated from go/dsa/dp/rod_cutting.go
"""


def max_profit_rod_cutting(length: int, sale_price: list[int]) -> int:
    """
    Rod Cutting problem <= unbounded knapsack shape, 1-D Tabulation

    dp[i] is the best price for a rod of length i: the best over every length
    of the first piece, its price plus the best for the rest.

    Time: O(length²)
    Space: O(length)
    translated from go/dsa/dp/rod_cutting.go (maxProfitRodCutting)
    """
    dp = [0] * (length + 1)
    for i in range(1, length + 1):
        dp[i] = max(dp[i - piece] + sale_price[piece - 1] for piece in range(1, i + 1))
    return dp[length]


def max_total_profit(rods: list[int], sale_price: float, cost_per_cut: float) -> float:
    """
    You are given a list of rod lengths, and you may cut any rod into smaller
    pieces to produce rods of a single chosen integer length (sale_length).
    Each cut costs cost_per_cut, and each resulting rod of length sale_length
    earns revenue equal to sale_length × sale_price.

    pieces, leftover = divmod(L, sale_length)
    cuts = pieces if leftover else pieces - 1
    revenue = pieces * sale_length * sale_price
    cost = cuts * cost_per_cut
    rod_profit = revenue - cost, and a rod that would lose money is left uncut

    Time: O(max(rods) × len(rods))
    Space: O(1)
    translated from go/dsa/dp/rod_cutting.go (maxTotalProfit)
    """
    best = 0.0
    for sale_length in range(1, max(rods) + 1):
        total = 0.0
        for rod in rods:
            pieces, leftover = divmod(rod, sale_length)
            if pieces == 0:
                continue
            cuts = pieces if leftover else pieces - 1
            total += max(pieces * sale_length * sale_price - cuts * cost_per_cut, 0.0)
        best = max(best, total)
    return best
