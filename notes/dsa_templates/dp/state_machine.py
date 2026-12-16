"""State-machine DP: a few states per step, each fed by the states that can
move into it. Draw the diagram first; the code is one term per arrow, and
all states update from the previous step at once (tuple assignment).
"""

from math import inf


def max_profit_cooldown(prices: list[int]) -> int:
    """rest --buy--> hold --sell--> sold --wait--> rest. 309, 122.

    >>> max_profit_cooldown([1, 2, 3, 0, 2]), max_profit_cooldown([1])
    (3, 0)
    """
    hold, sold, rest = -inf, 0, 0
    for p in prices:
        hold, sold, rest = max(hold, rest - p), hold + p, max(rest, sold)  # SLOT: one term per arrow
    return int(max(sold, rest))


def max_profit_fee(prices: list[int], fee: int) -> int:
    """Two states, cash and hold; the fee is paid on each sale. 714, 122.

    >>> max_profit_fee([1, 3, 2, 8, 4, 9], 2), max_profit_fee([1, 3, 7, 5, 10, 3], 3)
    (8, 6)
    """
    cash, hold = 0, -prices[0]
    for p in prices[1:]:
        cash, hold = max(cash, hold + p - fee), max(hold, cash - p)
    return cash


def max_profit_k(k: int, prices: list[int]) -> int:
    """At most k transactions: buy[j] from sell[j-1], sell[j] from buy[j]. 188, 123, 121.

    >>> max_profit_k(2, [2, 4, 1]), max_profit_k(2, [3, 2, 6, 5, 0, 3]), max_profit_k(1, [7, 6, 4, 3, 1])
    (2, 7, 0)
    """
    buy = [-inf] * (k + 1)
    sell = [0] * (k + 1)
    for p in prices:
        for j in range(1, k + 1):
            buy[j] = max(buy[j], sell[j - 1] - p)
            sell[j] = max(sell[j], buy[j] + p)
    return int(sell[k])
