package dp

import "math"

// State-machine DP: at each step the process is in one of a few states
// (holding a share or not, cooling down, the j-th transaction), and each
// state's best value comes from the states that can move into it. Write the
// transitions as a small diagram first; the code is one line per arrow.
// All states update from the previous step's values, so assign them at once.

// MaxProfitCooldown returns the best profit with unlimited trades and a
// one-day cooldown after each sale. States: hold (own a share), sold (sold
// today, so cooling down tomorrow), rest (no share, free to buy).
//
//	rest --buy--> hold --sell--> sold --wait--> rest
//
// 309; drop the sold state for 122 (no cooldown).
func MaxProfitCooldown(prices []int) int {
	hold, sold, rest := math.MinInt/2, 0, 0
	for _, p := range prices {
		hold, sold, rest = max(hold, rest-p), hold+p, max(rest, sold) // SLOT: one term per arrow
	}
	return max(sold, rest)
}

// MaxProfitFee returns the best profit with unlimited trades and a fee per
// sale. Two states: cash (no share) and hold. 714, 122 (fee 0).
func MaxProfitFee(prices []int, fee int) int {
	cash, hold := 0, -prices[0]
	for _, p := range prices[1:] {
		cash, hold = max(cash, hold+p-fee), max(hold, cash-p)
	}
	return cash
}

// MaxProfitK returns the best profit with at most k transactions. buy[j] is
// the best balance while holding the j-th share, sell[j] after selling it;
// buy[j] comes from sell[j-1]. Updating in place within a day only allows a
// buy and a sell on the same day, which earns nothing, so it is harmless.
// 188, 123 (k = 2), 121 (k = 1).
func MaxProfitK(k int, prices []int) int {
	buy := make([]int, k+1)
	sell := make([]int, k+1)
	for j := range buy {
		buy[j] = math.MinInt / 2 // can't hold a share before buying one
	}
	for _, p := range prices {
		for j := 1; j <= k; j++ {
			buy[j] = max(buy[j], sell[j-1]-p)
			sell[j] = max(sell[j], buy[j]+p)
		}
	}
	return sell[k]
}
