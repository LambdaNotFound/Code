"""Sequence DP: dp[i][j] describes the prefixes a[:i] and b[:j], with a row and
column of padding for the empty prefixes. The cell rule looks at the last
characters: match, or drop one from either side. LIS closes the module.
"""

from bisect import bisect_left


def _lcs_table(a: str, b: str) -> list[list[int]]:
    dp = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]  # not [[0]*m]*n: that aliases rows
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            if a[i - 1] == b[j - 1]:  # SLOT: the cell rule
                dp[i][j] = dp[i - 1][j - 1] + 1
            else:
                dp[i][j] = max(dp[i - 1][j], dp[i][j - 1])
    return dp


def longest_common_subsequence(a: str, b: str) -> int:
    """LCS length. 1143, 583, 712, 1035.

    >>> longest_common_subsequence("abcde", "ace"), longest_common_subsequence("abc", "def")
    (3, 0)
    """
    return _lcs_table(a, b)[-1][-1]


def lcs_string(a: str, b: str) -> str:
    """One LCS, by walking the table back from the bottom-right. 1092.

    >>> lcs_string("abcde", "ace"), lcs_string("abc", "def")
    ('ace', '')
    """
    dp = _lcs_table(a, b)
    out = []
    i, j = len(a), len(b)
    while i and j:
        if a[i - 1] == b[j - 1]:
            out.append(a[i - 1])
            i, j = i - 1, j - 1
        elif dp[i - 1][j] >= dp[i][j - 1]:
            i -= 1
        else:
            j -= 1
    return "".join(reversed(out))


def min_distance(a: str, b: str) -> int:
    """Edit distance with one rolling row; diag saves dp[i-1][j-1]. 72, 161.

    >>> min_distance("horse", "ros"), min_distance("intention", "execution"), min_distance("", "a"), min_distance("abc", "abc")
    (3, 5, 1, 0)
    """
    row = list(range(len(b) + 1))  # dp[0][j] = j inserts
    for i in range(1, len(a) + 1):
        diag, row[0] = row[0], i  # dp[i-1][0], then dp[i][0] = i deletes
        for j in range(1, len(b) + 1):
            up = row[j]  # dp[i-1][j]
            row[j] = diag if a[i - 1] == b[j - 1] else 1 + min(diag, up, row[j - 1])
            diag = up
    return row[-1]


def is_match(s: str, p: str) -> bool:
    """Wildcard match: '?' one char, '*' any run. 44; 10 changes the '*' rule.

    >>> [is_match(*t) for t in [("aa", "a"), ("aa", "*"), ("cb", "?a"), ("adceb", "*a*b"), ("acdcb", "a*c?b"), ("", "**")]]
    [False, True, False, True, False, True]
    """
    dp = [[False] * (len(p) + 1) for _ in range(len(s) + 1)]
    dp[0][0] = True
    for j in range(1, len(p) + 1):
        dp[0][j] = dp[0][j - 1] and p[j - 1] == "*"
    for i in range(1, len(s) + 1):
        for j in range(1, len(p) + 1):
            if p[j - 1] == "*":  # SLOT: the pattern's cell rules
                dp[i][j] = dp[i][j - 1] or dp[i - 1][j]  # match nothing, or one more char
            elif p[j - 1] in ("?", s[i - 1]):
                dp[i][j] = dp[i - 1][j - 1]
    return dp[-1][-1]


def length_of_lis(nums: list[int]) -> int:
    """Patience sorting: tails[k] = smallest tail of an increasing run of length k+1. 300, 354.

    >>> length_of_lis([10, 9, 2, 5, 3, 7, 101, 18]), length_of_lis([0, 1, 0, 3, 2, 3]), length_of_lis([7, 7, 7])
    (4, 4, 1)
    """
    tails: list[int] = []
    for v in nums:
        i = bisect_left(tails, v)  # SLOT: bisect_right for non-decreasing
        if i == len(tails):
            tails.append(v)
        else:
            tails[i] = v
    return len(tails)
