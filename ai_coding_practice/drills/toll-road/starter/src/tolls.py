"""Bills trips on a toll road."""


def load_log(path):
    """Return the prices at the start, and the log.

    The log holds ("trip", first, last) and ("set", gate, price).
    """
    with open(path) as source:
        prices, *lines = source.read().splitlines()
    entries = [line.split() for line in lines]
    return [int(price) for price in prices.split()], [(kind, int(a), int(b)) for kind, a, b in entries]


def trip_costs(prices, log):
    """What each trip costs: the gates from first up to, not including, last."""
    prices = list(prices)
    costs = []
    for kind, first, second in log:
        if kind == "set":
            prices[first] = second
        else:
            costs.append(sum(prices[first:second]))
    return costs
