"""Dynamic programming deep dive: the method on one problem, solved every way.

House Robber (198) solved as plain recursion, top-down memoization, a
bottom-up table, constant space, and with the chosen houses reconstructed.
The sibling modules hold one family of state shapes each:

    linear.py         dp[i] over a prefix              91, 53, 152, 139
    knapsack.py       dp[capacity] over items          0/1, unbounded, counting
    sequences.py      dp[i][j] over two prefixes       1143, 72, 44, 300
    grid.py           dp[r][c] over cells              63, 64, 221
    interval.py       dp[i][j] over a substring        647, 516, 312
    state_machine.py  a few states per step            309, 714, 188
    tree.py           a tuple per subtree              337
    digit.py          (position, tight, state)         233

The method: name the state in words, write the transition from the last
decision, list the base cases, pick an order (a memo finds it for you), name
the answer, then shrink the space. Python stops near 1000 recursive calls,
so top-down only fits shallow state chains; past that, go bottom-up. Lines
marked SLOT change from problem to problem.
"""

from functools import cache


def rob_naive(nums: list[int]) -> int:
    """best(i) = most money from the first i houses; exponential without a memo.

    >>> rob_naive([2, 7, 9, 3, 1])
    12
    """

    def best(i: int) -> int:
        if i == 0:
            return 0
        if i == 1:
            return nums[0]
        return max(best(i - 1), best(i - 2) + nums[i - 1])

    return best(len(nums))


def rob_memo(nums: list[int]) -> int:
    """Top-down: the same recursion, each state computed once. O(n). 198.

    >>> rob_memo([2, 7, 9, 3, 1]), rob_memo([1, 2, 3, 1])
    (12, 4)
    """

    @cache  # nested, so the cache dies with the call
    def best(i: int) -> int:
        if i == 0:
            return 0
        if i == 1:
            return nums[0]
        return max(best(i - 1), best(i - 2) + nums[i - 1])  # SLOT: the transition

    return best(len(nums))


def _rob_table(nums: list[int]) -> list[int]:
    dp = [0] * (len(nums) + 1)
    dp[1] = nums[0]
    for i in range(2, len(nums) + 1):
        dp[i] = max(dp[i - 1], dp[i - 2] + nums[i - 1])
    return dp


def rob_table(nums: list[int]) -> int:
    """Bottom-up: dp[i] filled in increasing i. O(n) time and space, no recursion.

    >>> rob_table([2, 7, 9, 3, 1])
    12
    """
    return _rob_table(nums)[-1]


def rob(nums: list[int]) -> int:
    """Only the last two states: O(1) space. 198, 213, 740, 2560.

    >>> rob([2, 7, 9, 3, 1]), rob([1, 2, 3, 1]), rob([2, 1, 1, 2])
    (12, 4, 4)
    """
    prev2 = prev1 = 0  # best(i-2), best(i-1)
    for v in nums:
        prev2, prev1 = prev1, max(prev1, prev2 + v)
    return prev1


def rob_houses(nums: list[int]) -> list[int]:
    """Indices of a best set of houses, walking the table back from the answer.

    >>> rob_houses([2, 7, 9, 3, 1]), rob_houses([1, 2, 3, 1]), rob_houses([2, 1, 1, 2])
    ([0, 2, 4], [0, 2], [0, 3])
    >>> from itertools import product
    >>> all(
    ...     rob_naive(list(p)) == rob_memo(list(p)) == rob_table(list(p)) == rob(list(p))
    ...     == sum(p[h] for h in rob_houses(list(p)))
    ...     for n in range(1, 7) for p in product(range(4), repeat=n)
    ... )
    True
    """
    dp = _rob_table(nums)
    houses = []
    i = len(nums)
    while i > 0:
        if dp[i] == dp[i - 1]:
            i -= 1  # skipping house i-1 was optimal
        else:
            houses.append(i - 1)
            i -= 2
    return houses[::-1]
