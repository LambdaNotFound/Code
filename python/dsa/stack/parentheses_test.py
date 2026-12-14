"""
Unit tests for parentheses.py — LeetCode 32: Longest Valid Parentheses,
1249: Minimum Remove to Make Valid Parentheses, 921: Minimum Add to Make
Parentheses Valid, 20: Valid Parentheses
"""

import random
from itertools import combinations

import pytest

from dsa.stack.parentheses import Solution


METHODS = [
    "longestValidParentheses",
    "longestValidParenthesesDP",
    "longestValidParenthesesTwoPointers",
]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("s, want", [
    # same cases as Test_longestValidParentheses in go/dsa/stack/parentheses_test.go
    ("(()",    2),
    (")()())", 4),
    ("",       0),
    ("(((",    0),
    (")))",    0),
    ("()()",   4),
    ("(())",   4),
    ("()(())", 6),
    ("()((",   2),
    ("()",     2),
    ("())()(", 2),

    # longest run in the middle, between resets
    ("(()))())(", 4),
    (")()())()()(", 4),
    ("()(()",  2),
    # unmatched '(' on the left: only the right-to-left pass finds it
    ("(()(((()", 2),
    # nested groups joined to earlier ones (DP case 2 with dp[j-1])
    (")(((((()())()()))()(()))(", 22),

    # single chars
    ("(",      0),
    (")",      0),
])
def test_longestValidParentheses(s, want, method):
    assert getattr(Solution(), method)(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_minRemoveToMakeValid in go/dsa/stack/parentheses_test.go
    ("a(b)c",     "a(b)c"),
    ("a)b(c)d",   "ab(c)d"),
    ("a(b(c",     "abc"),
    (")a(b))c(",  "a(b)c"),
    ("(()",       "()"),
    ("))((",      ""),
    ("(",         ""),
    ("abcde",     "abcde"),
    ("a((b)c)d)", "a((b)c)d"),
])
def test_minRemoveToMakeValid(s, want):
    assert Solution().minRemoveToMakeValid(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_minAddToMakeValid in go/dsa/stack/parentheses_test.go
    ("()",     0),
    ("(())",   0),
    ("(",      1),
    (")",      1),
    ("())((",  3),
    ("())",    1),
    ("(((",    3),
    ("((((",   4),
    ("))))",   4),
    ("))((",   4),
    ("()))((", 4),
])
def test_minAddToMakeValid(s, want):
    assert Solution().minAddToMakeValid(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_isValid in go/dsa/stack/parentheses_test.go
    ("()",     True),
    ("()[]{}", True),
    ("(]",     False),
    ("([{}])", True),
    ("(((",    False),
    (")))",    False),
    ("([)]",   False),
    ("(",      False),

    # closer before any opener, extra closer, extra opener
    ("){",     False),
    ("())",    False),
    ("(()",    False),
])
def test_isValid(s, want):
    assert Solution().isValid(s) == want


# ---- brute-force oracles ----

def balanced(s: str) -> bool:
    """Whether the '(' and ')' in s match; other characters are ignored."""
    depth = 0
    for ch in s:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth < 0:
                return False
    return depth == 0


def longest_valid_brute(s: str) -> int:
    """Check every even-length substring."""
    return max((j - i for i in range(len(s)) for j in range(i + 2, len(s) + 1, 2)
                if balanced(s[i:j])), default=0)


def min_removals_brute(s: str) -> int:
    """Try deleting every set of positions, smallest sets first. The fewest
    deletions that balance s also equal the fewest insertions: each
    unmatched parenthesis needs one or the other."""
    for r in range(len(s) + 1):
        for drop in combinations(range(len(s)), r):
            if balanced("".join(ch for i, ch in enumerate(s) if i not in drop)):
                return r
    raise AssertionError("unreachable")


def is_subsequence(sub: str, s: str) -> bool:
    it = iter(s)
    return all(ch in it for ch in sub)


def valid_brute(s: str) -> bool:
    """Delete adjacent matching pairs until none is left."""
    while True:
        nxt = s.replace("()", "").replace("[]", "").replace("{}", "")
        if nxt == s:
            return s == ""
        s = nxt


def rand_str(rng: random.Random, alphabet: str, lo: int, hi: int) -> str:
    return "".join(rng.choice(alphabet) for _ in range(rng.randint(lo, hi)))


def test_parentheses_match_brute():
    rng = random.Random(1)
    sol = Solution()
    for _ in range(1500):
        p = rand_str(rng, "()", 0, 14)
        want = longest_valid_brute(p)
        for method in METHODS:
            assert getattr(sol, method)(p) == want, (method, p)

        p = rand_str(rng, "()", 1, 10)
        assert sol.minAddToMakeValid(p) == min_removals_brute(p), p

        # 1249: any answer counts if it is a balanced subsequence with the
        # fewest removals
        q = rand_str(rng, "()a", 1, 10)
        got = sol.minRemoveToMakeValid(q)
        assert balanced(got) and is_subsequence(got, q), (q, got)
        assert len(q) - len(got) == min_removals_brute(q), (q, got)

        v = rand_str(rng, "()[]{}", 1, 10)
        assert sol.isValid(v) == valid_brute(v), v


def test_parentheses_large_inputs():
    sol = Solution()
    # 32 at 3·10^4
    for s, want in [
        ("()" * 15000, 30000),
        ("(" * 15000 + ")" * 15000, 30000),
        ("(" + "()" * 14999, 29998),
        ("()" * 7499 + ")" + "()" * 7500, 15000),
        (")(" * 15000, 29998),
        (")" * 15000 + "(" * 15000, 0),
    ]:
        for method in METHODS:
            assert getattr(sol, method)(s) == want, (method, len(s))

    # 1249 at 10^5
    assert sol.minRemoveToMakeValid("(a" * 50000) == "a" * 50000
    assert sol.minRemoveToMakeValid(")" * 50000 + "(" * 50000) == ""
    nested = "(" * 50000 + ")" * 50000
    assert sol.minRemoveToMakeValid(nested) == nested

    # 921 at 1000
    assert sol.minAddToMakeValid(")" * 500 + "(" * 500) == 1000

    # 20 at 10^4
    opens = "([{" * 1666
    closes = opens[::-1].translate(str.maketrans("([{", ")]}"))
    assert sol.isValid(opens + closes)
    assert not sol.isValid(opens + closes[1:] + ")")
