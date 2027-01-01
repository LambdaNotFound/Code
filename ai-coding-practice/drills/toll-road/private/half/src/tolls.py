"""Bills trips on a toll road."""

from itertools import accumulate


def load_log(path):
    """Return the prices at the start, and the log.

    The log holds ("trip", first, last) and ("set", gate, price).
    """
    with open(path) as source:
        prices, *lines = source.read().splitlines()
    entries = [line.split() for line in lines]
    return [int(price) for price in prices.split()], [(kind, int(a), int(b)) for kind, a, b in entries]


def trip_costs(prices, log):
    """Running totals, made again after every new price."""
    prices = list(prices)
    totals = None
    costs = []
    for kind, first, second in log:
        if kind == "set":
            prices[first] = second
            totals = None
        else:
            if totals is None:
                totals = [0, *accumulate(prices)]
            costs.append(totals[second] - totals[first])
    return costs
