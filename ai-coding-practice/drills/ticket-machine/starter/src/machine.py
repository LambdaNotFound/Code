"""Sells tickets."""


class Machine:
    def __init__(self, till, price):
        self.till = till
        self.price = price

    def buy(self, coins):
        """Return whether a ticket comes out, and the coins that come out."""
        paid = sum(coins)
        if paid < self.price:
            return False, coins
        self.till.add(coins)
        change = self.till.pay_out(paid - self.price)
        if change is None:
            return False, self.till.pay_out(paid)
        return True, change
