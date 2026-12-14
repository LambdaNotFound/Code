"""
Unit tests for stack.py — LeetCode 150, 844, 735, 1209 and 394
"""

import random
import re

import pytest

from dsa.stack.stack import Solution


@pytest.mark.parametrize("tokens, want", [
    # same cases as Test_evalRPN in go/dsa/stack/stack_test.go
    (["2", "1", "+", "3", "*"], 9),
    (["4", "13", "5", "/", "+"], 6),
    (["10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+"], 22),
    (["3", "4", "-"], -1),
    (["-3", "4", "*"], -12),
    (["4", "3", "/"], 1),
    (["-7", "3", "/"], -2),  # truncates toward zero, where // gives -3
    (["7", "-3", "/"], -2),
    (["42"], 42),
])
def test_evalRPN(tokens, want):
    assert Solution().evalRPN(tokens) == want


BACKSPACE_METHODS = ["backspaceCompare", "backspaceCompareTwoPointers"]


@pytest.mark.parametrize("method", BACKSPACE_METHODS)
@pytest.mark.parametrize("s, t, want", [
    # same cases as Test_backspaceCompare in go/dsa/stack/stack_test.go
    ("ab#c", "ad#c", True),
    ("ab##", "c#d#", True),
    ("a#c", "b", False),
    ("###", "##", True),
    ("abc", "abc", True),
    ("abc", "def", False),
    ("#a", "a", True),
    ("a##b", "#b", True),
    ("ab", "b", False),
    ("a#", "b", False),
])
def test_backspaceCompare(method, s, t, want):
    assert getattr(Solution(), method)(s, t) == want


@pytest.mark.parametrize("asteroids, want", [
    # same cases as Test_asteroidCollision in go/dsa/stack/stack_test.go
    ([5, 10, -5], [5, 10]),
    ([8, -8], []),
    ([10, 2, -5], [10]),
    ([1, 2, 3], [1, 2, 3]),
    ([-1, -2, -3], [-1, -2, -3]),
    ([-2, -1, 1, 2], [-2, -1, 1, 2]),
    ([1, -2, 2, -1], [-2, 2]),
    ([-5, 5], [-5, 5]),
])
def test_asteroidCollision(asteroids, want):
    assert Solution().asteroidCollision(asteroids) == want


REMOVE_METHODS = ["removeDuplicates", "removeDuplicatesRescan"]


@pytest.mark.parametrize("method", REMOVE_METHODS)
@pytest.mark.parametrize("s, k, want", [
    # cascade: eee removed → bbb merged → ddd removed → "aa"
    ("deeedbbcccbdaa",      3,  "aa"),
    # interleaved pairs all collapse
    ("pbbcggttciiippooaais", 2,  "ps"),
    # no duplicates of size k — unchanged
    ("abcd",                2,  "abcd"),
    # all pairs removed
    ("aabbcc",              2,  ""),
    # single character, no removal
    ("a",                   2,  "a"),
    # cascading triples
    ("aaabcccbbddd",        3,  ""),
    # partial match: two b's remain after removing ccc
    ("abbccc",              3,  "abb"),
    # only one type of char, exact multiple
    ("aaaa",                2,  ""),
    # only one type of char, not a multiple
    ("aaaaa",               2,  "a"),
    # from Test_removeDuplicates in go/dsa/stack/stack_test.go
    ("abc",                 3,  "abc"),
    ("aaa",                 3,  ""),
    ("aaabbbccc",           3,  ""),
    ("abbbaac",             3,  "c"),
])
def test_remove_duplicates(method, s, k, want):
    fn = getattr(Solution(), method)
    assert fn(s, k) == want


@pytest.mark.parametrize("s, want", [
    # LeetCode examples
    ("3[a]2[bc]",      "aaabcbc"),
    ("3[a2[c]]",       "accaccacc"),
    ("2[abc]3[cd]ef",  "abcabccdcdcdef"),

    # Single character repeated
    ("4[x]",           "xxxx"),

    # No brackets — returned as-is
    ("abc",            "abc"),

    # Nested two levels deep
    ("2[3[a]]",        "aaaaaa"),

    # Multiple groups
    ("2[ab]3[c]",      "ababccc"),

    # from Test_decodeString in go/dsa/stack/stack_test.go
    ("1[a]",           "a"),
    ("1[abc]",         "abc"),
    ("10[a]",          "aaaaaaaaaa"),
    ("2[3[2[a]]]",     "a" * 12),
    ("2[a3[b]]",       "abbbabbb"),
    ("1[a]2[b]3[c]",   "abbccc"),
    ("x2[y]z",         "xyyz"),
    ("a2[b]c3[d]e",    "abbcddde"),
    ("2[a2[bc]]",      "abcbcabcbc"),
])
def test_decodeString(s, want):
    assert Solution().decodeString(s) == want


# ---- brute-force oracles ----

def rpn_case(rng: random.Random, depth: int):
    """A random expression tree, as (value, RPN tokens). The value is None
    for a division by zero or a value outside 32 bits, which LeetCode's
    inputs never have."""
    if depth == 0 or rng.random() < 1 / 3:
        v = rng.randint(-200, 200)
        return v, [str(v)]
    op = rng.choice("+-*/")
    a, ta = rpn_case(rng, depth - 1)
    b, tb = rpn_case(rng, depth - 1)
    if a is None or b is None or (op == "/" and b == 0):
        return None, ta + tb + [op]
    if op == "+":
        v = a + b
    elif op == "-":
        v = a - b
    elif op == "*":
        v = a * b
    else:
        v = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)
    return (v if -2**31 <= v < 2**31 else None), ta + tb + [op]


def typed_brute(s: str) -> str:
    """Delete the first '#' and the letter before it until none is left."""
    while "#" in s:
        i = s.index("#")
        s = s[i + 1:] if i == 0 else s[:i - 1] + s[i + 1:]
    return s


def asteroid_brute(a: list[int]) -> list[int]:
    """Resolve the first meeting pair until there is none."""
    a = list(a)
    while True:
        i = next((i for i in range(len(a) - 1) if a[i] > 0 > a[i + 1]), None)
        if i is None:
            return a
        if a[i] > -a[i + 1]:
            del a[i + 1]
        elif a[i] < -a[i + 1]:
            del a[i]
        else:
            del a[i:i + 2]


def remove_duplicates_brute(s: str, k: int) -> str:
    """Delete the first run of k equal letters until there is none."""
    while True:
        i = next((i for i in range(len(s) - k + 1) if s[i:i + k] == s[i] * k), None)
        if i is None:
            return s
        s = s[:i] + s[i + k:]


INNERMOST = re.compile(r"(\d+)\[([a-z]*)\]")


def decode_brute(s: str) -> str:
    """Expand innermost groups, which hold no bracket, until none is left."""
    while INNERMOST.search(s):
        s = INNERMOST.sub(lambda m: m.group(2) * int(m.group(1)), s)
    return s


def rand_str(rng: random.Random, alphabet: str, lo: int, hi: int) -> str:
    return "".join(rng.choice(alphabet) for _ in range(rng.randint(lo, hi)))


def test_stack_matches_brute():
    rng = random.Random(1)
    sol = Solution()
    for _ in range(2000):
        value, tokens = rpn_case(rng, 4)
        if value is not None:
            assert sol.evalRPN(tokens) == value, tokens

        s, t = rand_str(rng, "ab#", 1, 10), rand_str(rng, "ab#", 1, 10)
        want = typed_brute(s) == typed_brute(t)
        for method in BACKSPACE_METHODS:
            assert getattr(sol, method)(s, t) == want, (method, s, t)

        asteroids = [rng.randint(1, 5) * rng.choice((1, -1)) for _ in range(rng.randint(2, 10))]
        assert sol.asteroidCollision(list(asteroids)) == asteroid_brute(asteroids), asteroids

        k = rng.randint(2, 4)
        d = rand_str(rng, "abc", 1, 15)
        for method in REMOVE_METHODS:
            assert getattr(sol, method)(d, k) == remove_duplicates_brute(d, k), (method, d, k)

        def encode(depth: int) -> str:
            out = ""
            for _ in range(rng.randint(1, 3)):
                if depth > 0 and rng.random() < 0.5:
                    out += f"{rng.randint(1, 12)}[{encode(depth - 1)}]"
                else:
                    out += rng.choice("xyz")
            return out

        e = encode(3)
        if len(e) <= 30:
            assert sol.decodeString(e) == decode_brute(e), e


def test_stack_large_inputs():
    sol = Solution()
    # 150: 10^4 tokens, once as a chain and once with every number pushed first
    assert sol.evalRPN(["1"] + ["1", "+"] * 4999) == 5000
    assert sol.evalRPN(["1"] * 5000 + ["+"] * 4999) == 5000

    # 735: 10^4 asteroids, the last one destroys the rest
    assert sol.asteroidCollision([1 + i % 999 for i in range(9999)] + [-1000]) == [-1000]

    # 1209 at n = 10^5, k = 10^4: no run reaches k. The rescan version is
    # O(n·k) on this shape, so it runs it with k = 20
    no_run = (("a" * 9999 + "b") * 10)[:100000]
    assert sol.removeDuplicates(no_run, 10000) == no_run
    short_runs = ("a" * 19 + "b") * 5000
    assert sol.removeDuplicatesRescan(short_runs, 20) == short_runs
    half = "ab" * 25000
    for method in REMOVE_METHODS:
        # a palindrome with no adjacent pair cascades to nothing with k = 2
        assert getattr(sol, method)(half + half[::-1], 2) == "", method
        assert getattr(sol, method)("a" * 100000, 10000) == "", method

    # 394: the output limit, 10^5, from 11 characters
    assert sol.decodeString("300[300[a]]") == "a" * 90000
    assert sol.decodeString("2[2[2[2[2[2[2[2[ab]]]]]]]]") == "ab" * 256
