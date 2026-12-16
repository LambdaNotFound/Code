"""Top-down DP: a recursive function over a small state, each state's answer
cached the first time it is computed.

functools.cache is the memo. Define the cached function inside the solver so
its cache dies with the call instead of growing across test cases. Python
stops near 1000 frames: when the recursion can go deeper, write the same
recurrence bottom-up (see ../dp). Lines marked SLOT change per problem.
"""

from functools import cache


def climb_stairs(n: int) -> int:
    """Ways to climb n steps taking 1 or 2 at a time. 70, 746, 509.

    >>> climb_stairs(2), climb_stairs(5), climb_stairs(45)
    (2, 8, 1836311903)
    """

    @cache
    def ways(i: int) -> int:
        if i <= 1:  # SLOT: base cases
            return 1
        return ways(i - 1) + ways(i - 2)  # SLOT: recurrence

    return ways(n)


def word_break(s: str, words: list[str]) -> bool:
    """Whether s splits into dictionary words; state = start index. 139, 140, 472.

    >>> word_break("leetcode", ["leet", "code"])
    True
    >>> word_break("catsandog", ["cats", "dog", "sand", "and", "cat"])
    False
    >>> word_break("a" * 299 + "b", ["a", "aa", "aaa", "aaaa"])  # max length; exponential without the memo
    False
    """
    vocab = set(words)
    longest = max(map(len, vocab))

    @cache
    def can(i: int) -> bool:
        if i == len(s):
            return True
        # A plain loop, not any(genexpr): a generator adds a frame per level,
        # and 300 levels is LeetCode's maximum depth here.
        for j in range(i + 1, min(len(s), i + longest) + 1):
            if s[i:j] in vocab and can(j):  # SLOT: transition
                return True
        return False

    return can(0)


def unique_paths(m: int, n: int) -> int:
    """Right/down paths across an m x n grid; a 2-D state. 62, 63, 64.

    >>> unique_paths(3, 7), unique_paths(3, 2)
    (28, 3)
    """

    @cache
    def paths(r: int, c: int) -> int:
        if r == 0 or c == 0:
            return 1
        return paths(r - 1, c) + paths(r, c - 1)

    return paths(m - 1, n - 1)
