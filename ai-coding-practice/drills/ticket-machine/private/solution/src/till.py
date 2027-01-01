"""The coins inside the machine."""

COINS = [100, 50, 20, 10]


class Till:
    def __init__(self, counts):
        self.counts = dict(counts)  # coin -> how many

    def add(self, coins):
        for coin in coins:
            self.counts[coin] += 1

    def pay_out(self, amount, largest=0):
        """Take out coins worth the amount. Return them, or None."""
        if amount == 0:
            return []
        for index in range(largest, len(COINS)):
            coin = COINS[index]
            if coin <= amount and self.counts[coin] > 0:
                self.counts[coin] -= 1
                rest = self.pay_out(amount - coin, index)
                if rest is not None:
                    return [coin] + rest
                self.counts[coin] += 1
        return None
