package dp

import "math"

/**
 * 121. Best Time to Buy and Sell Stock
 *
 * Buy on one day and sell on a later one; return the most profit, or 0.
 *
 * Track the lowest price so far: selling today earns today's price minus it.
 *
 * Time: O(n)
 * Space: O(1)
 */
func maxProfit(prices []int) int {
	lowest, profit := math.MaxInt, 0
	for _, price := range prices {
		profit = max(profit, price-lowest)
		lowest = min(lowest, price)
	}
	return profit
}
