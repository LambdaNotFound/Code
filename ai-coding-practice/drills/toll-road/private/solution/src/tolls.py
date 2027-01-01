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
    size = 300  # gates per block, about the square root of their number
    blocks = [sum(prices[start : start + size]) for start in range(0, len(prices), size)]

    def cost_up_to(gate):
        block = gate // size
        return block, sum(prices[block * size : gate])

    costs = []
    for kind, first, second in log:
        if kind == "set":
            blocks[first // size] += second - prices[first]
            prices[first] = second
        else:
            low, before = cost_up_to(first)
            high, after = cost_up_to(second)
            costs.append(sum(blocks[low:high]) + after - before)
    return costs
