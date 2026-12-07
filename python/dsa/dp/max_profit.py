"""
LeetCode DP problems: best time to buy and sell stock

translated from go/dsa/dp/max_profit.go
"""


class Solution:
    """
    121. Best Time to Buy and Sell Stock

    Buy on one day and sell on a later one; return the most profit, or 0.

    Track the lowest price so far: selling today earns today's price minus it.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/dp/max_profit.go
    """

    def maxProfit(self, prices: list[int]) -> int:
        lowest, profit = prices[0], 0
        for price in prices:
            profit = max(profit, price - lowest)
            lowest = min(lowest, price)
        return profit
