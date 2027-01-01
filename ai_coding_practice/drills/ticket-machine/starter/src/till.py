"""The coins inside the machine."""

COINS = [100, 50, 20, 10]


class Till:
    def __init__(self, counts):
        self.counts = dict(counts)  # coin -> how many

    def add(self, coins):
        for coin in coins:
            self.counts[coin] += 1

    def pay_out(self, amount):
        """Take out coins worth the amount. Return them, or None."""
        coins = []
        for coin in COINS:
            while coin <= amount and self.counts[coin] > 0:
                self.counts[coin] -= 1
                coins.append(coin)
                amount -= coin
        if amount > 0:
            self.add(coins)
            return None
        return coins
