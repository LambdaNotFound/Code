"""
Unit tests for string.py — LeetCode 8, 67, 409, 49, 125, 680, 1216, 14,
179, 1047, 13, 443 and 415
"""

import random
from collections import Counter
from decimal import Decimal, localcontext
from itertools import combinations, permutations

import pytest

from dsa.string.string import Solution


def normalize(groups: list[list[str]]) -> list[list[str]]:
    """Groups and the strings in them come in any order; sort both."""
    return sorted(sorted(g) for g in groups)


@pytest.mark.parametrize("strs, want", [
    # same cases as Test_groupAnagrams in go/dsa/string/string_test.go
    (["eat", "tea", "tan", "ate", "nat", "bat"], [["bat"], ["nat", "tan"], ["ate", "eat", "tea"]]),
    ([""],               [[""]]),
    (["a"],              [["a"]]),
    (["ab", "ba", "ab"], [["ab", "ab", "ba"]]),

    (["", ""],           [["", ""]]),
    (["abc", "bca", "cab", "d"], [["abc", "bca", "cab"], ["d"]]),
    # same letters, different counts
    (["aab", "abb"],     [["aab"], ["abb"]]),
    # same character sum, different letters
    (["bdddddddddd", "bbbbbbbbbbc"], [["bdddddddddd"], ["bbbbbbbbbbc"]]),
])
def test_groupAnagrams(strs, want):
    assert normalize(Solution().groupAnagrams(strs)) == normalize(want)


@pytest.mark.parametrize("s, want", [
    # same cases as Test_myAtoi in go/dsa/string/string_test.go
    ("42", 42),
    (" -042", -42),
    ("1337c0d3", 1337),
    ("0-1", 0),
    ("words and 987", 0),
    ("+100", 100),
    ("", 0),
    ("   ", 0),
    ("9999999999", 2147483647),
    ("-9999999999", -2147483648),
    ("2147483647", 2147483647),
    ("-2147483648", -2147483648),
    ("2147483648", 2147483647),
    ("-2147483649", -2147483648),
    ("007", 7),
    ("42abc", 42),
    ("1 2", 1),  # a space after the start ends the number
    ("- 1", 0),
    ("  +0 123", 0),
    ("+-12", 0),
    ("3.14159", 3),
])
def test_myAtoi(s, want):
    assert Solution().myAtoi(s) == want


@pytest.mark.parametrize("a, b, want", [
    # same cases as Test_addBinary in go/dsa/string/string_test.go
    ("11", "1", "100"),
    ("1010", "1011", "10101"),
    ("0", "0", "0"),
    ("1", "0", "1"),
    ("111", "1", "1000"),
    ("1", "111", "1000"),
    ("11", "11", "110"),
])
def test_addBinary(a, b, want):
    assert Solution().addBinary(a, b) == want


PALINDROME_METHODS = ["longestPalindrome", "longestPalindromeAlt"]


@pytest.mark.parametrize("method", PALINDROME_METHODS)
@pytest.mark.parametrize("s, want", [
    # same cases as Test_longestPalindrome in go/dsa/string/string_test.go
    ("abccccdd", 7),
    ("a", 1),
    ("aaaa", 4),
    ("ab", 1),
    ("Aa", 1),
    ("aaabbbc", 5),
    ("abc", 1),
    ("aabbcc", 6),
])
def test_longestPalindrome(method, s, want):
    assert getattr(Solution(), method)(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_isPalindrome in go/dsa/string/string_test.go
    ("A man, a plan, a canal: Panama", True),
    ("race a car", False),
    (" ", True),
    ("a", True),
    ("   ", True),
    ("12321", True),
    ("0P", False),
    ("AbBa", True),
])
@pytest.mark.parametrize("method", ["isPalindrome", "isPalindromeTwoPointers"])
def test_isPalindrome(method, s, want):
    assert getattr(Solution(), method)(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_validPalindrome in go/dsa/string/string_test.go
    ("aba", True),
    ("abca", True),
    ("abc", False),
    ("a", True),
    ("racecar", True),
    ("abcbba", True),
    ("xabcba", True),
    ("abcbxa", True),
    ("abcxyba", False),
])
def test_validPalindrome(s, want):
    assert Solution().validPalindrome(s) == want


@pytest.mark.parametrize("s, k, want", [
    # same cases as Test_isValidPalindrome in go/dsa/string/string_test.go
    ("abcdeca", 2, True),
    ("abbababa", 1, True),
    ("abca", 1, True),
    ("abcd", 1, False),
    ("abcda", 2, True),
    ("xyz", 3, True),
    ("xyz", 1, False),
    ("aba", 1, True),
    ("a", 1, True),
    ("ab", 1, True),
    ("abcddcba", 1, True),
    ("abcdefgh", 2, False),
])
def test_isValidPalindrome(s, k, want):
    assert Solution().isValidPalindrome(s, k) == want


@pytest.mark.parametrize("strs, want", [
    # same cases as Test_longestCommonPrefix in go/dsa/string/string_test.go
    (["flower", "flow", "flight"], "fl"),
    (["dog", "racecar", "car"], ""),
    (["abc", "abc", "abc"], "abc"),
    (["hello"], "hello"),
    (["a", "b"], ""),
    (["", "abc"], ""),
    (["abc", "ab"], "ab"),
])
def test_longestCommonPrefix(strs, want):
    assert Solution().longestCommonPrefix(strs) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_largestNumber in go/dsa/string/string_test.go
    ([10, 2], "210"),
    ([3, 30, 34, 5, 9], "9534330"),
    ([0, 0], "0"),
    ([1], "1"),
    ([1, 1, 1], "111"),
    ([121, 12], "12121"),
])
def test_largestNumber(nums, want):
    assert Solution().largestNumber(nums) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_removeDuplicates in go/dsa/string/string_test.go
    ("abbaca", "ca"),
    ("abc", "abc"),
    ("aabbcc", ""),
    ("aabaa", "b"),
    ("a", "a"),
    ("azxxzy", "ay"),
    ("aaa", "a"),
])
def test_removeDuplicates(s, want):
    assert Solution().removeDuplicates(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_romanToInt in go/dsa/string/string_test.go
    ("III", 3),
    ("LVIII", 58),
    ("MCMXCIV", 1994),
    ("IV", 4),
    ("IX", 9),
    ("XL", 40),
    ("XC", 90),
    ("CD", 400),
    ("CM", 900),
    ("M", 1000),
])
def test_romanToInt(s, want):
    assert Solution().romanToInt(s) == want


@pytest.mark.parametrize("chars, want", [
    # same cases as Test_compress in go/dsa/string/string_test.go
    (list("aabbccc"), list("a2b2c3")),
    (list("a"), list("a")),
    (list("abbbbbbbbbbbb"), list("ab12")),
    (list("abc"), list("abc")),
    (list("xx"), list("x2")),
])
def test_compress(chars, want):
    n = Solution().compress(chars)
    assert n == len(want)
    assert chars[:n] == want


@pytest.mark.parametrize("num1, num2, want", [
    # same cases as Test_addStrings in go/dsa/string/string_test.go
    ("11", "123", "134"),
    ("456", "77", "533"),
    ("999", "1", "1000"),
    ("0", "0", "0"),
    ("1", "9999", "10000"),
    ("3", "4", "7"),
])
def test_addStrings(num1, num2, want):
    assert Solution().addStrings(num1, num2) == want


# ---- brute-force oracles ----

def atoi_by_rules(s: str) -> int:
    """LeetCode's steps one at a time, with Python's unbounded int, so it
    needs no early clamp."""
    i = 0
    while i < len(s) and s[i] == " ":
        i += 1
    start = i
    if i < len(s) and s[i] in "+-":
        i += 1
    digits_from = i
    while i < len(s) and s[i].isdigit():
        i += 1
    if i == digits_from:
        return 0
    return max(-2**31, min(2**31 - 1, int(s[start:i])))


def int_to_roman(n: int) -> str:
    out = ""
    for value, symbol in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"),
                          (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"),
                          (5, "V"), (4, "IV"), (1, "I")]:
        while n >= value:
            out += symbol
            n -= value
    return out


def min_deletions_brute(s: str) -> int:
    """Try deleting every set of positions, smallest sets first."""
    for r in range(len(s) + 1):
        for drop in combinations(range(len(s)), r):
            kept = "".join(ch for i, ch in enumerate(s) if i not in drop)
            if kept == kept[::-1]:
                return r
    raise AssertionError("unreachable")


def min_deletions_by_lcs(s: str) -> int:
    """The letters kept form the longest palindromic subsequence, the
    longest common subsequence of s and its reverse."""
    rev, n = s[::-1], len(s)
    prev = [0] * (n + 1)
    for i in range(1, n + 1):
        cur = [0] * (n + 1)
        for j in range(1, n + 1):
            cur[j] = prev[j - 1] + 1 if s[i - 1] == rev[j - 1] else max(prev[j], cur[j - 1])
        prev = cur
    return n - prev[n]


def run_length(chars: list[str]) -> list[str]:
    out: list[str] = []
    i = 0
    while i < len(chars):
        j = i
        while j < len(chars) and chars[j] == chars[i]:
            j += 1
        out.append(chars[i])
        if j - i > 1:
            out.extend(str(j - i))
        i = j
    return out


def rand_str(rng: random.Random, alphabet: str, lo: int, hi: int) -> str:
    return "".join(rng.choice(alphabet) for _ in range(rng.randint(lo, hi)))


def test_string_matches_brute():
    rng = random.Random(1)
    sol = Solution()
    for _ in range(1500):
        # 8: LeetCode's alphabet, plus runs of digits long enough to clamp
        s = rand_str(rng, " +-.0123456789a", 0, 14)
        if rng.random() < 0.25:
            s = rand_str(rng, " +-", 0, 3) + rand_str(rng, "0123456789", 9, 12)
        assert sol.myAtoi(s) == atoi_by_rules(s), s

        a = "1" + rand_str(rng, "01", 0, 30) if rng.random() < 0.8 else "0"
        b = "1" + rand_str(rng, "01", 0, 30)
        assert sol.addBinary(a, b) == bin(int(a, 2) + int(b, 2))[2:], (a, b)
        c = rng.choice("123456789") + rand_str(rng, "0123456789", 0, 25)
        d = rand_str(rng, "0123456789", 1, 1)
        assert sol.addStrings(c, d) == str(int(c) + int(d)), (c, d)
        assert sol.addStrings(d, c) == str(int(c) + int(d)), (d, c)

        # 409: the even part of every count, plus 1 if any count is odd
        p = rand_str(rng, "aAbBc", 1, 15)
        counts = Counter(p).values()
        want = sum(v // 2 * 2 for v in counts) + any(v % 2 for v in counts)
        for method in PALINDROME_METHODS:
            assert getattr(sol, method)(p) == want, (method, p)

        q = rand_str(rng, "aAbB1 ,:", 1, 12)
        kept = [ch for ch in q.lower() if ch.isalnum()]
        assert sol.isPalindrome(q) == (kept == kept[::-1]), q
        assert sol.isPalindromeTwoPointers(q) == (kept == kept[::-1]), q

        v = rand_str(rng, "abc", 1, 10)
        min_del = min_deletions_brute(v)
        assert sol.validPalindrome(v) == (min_del <= 1), v
        k = rng.randint(1, 4)
        assert sol.isValidPalindrome(v, k) == (min_del <= k), (v, k)

        strs = [rand_str(rng, "ab", 0, 5) for _ in range(rng.randint(1, 4))]
        lcp = strs[0]
        while not all(x.startswith(lcp) for x in strs):
            lcp = lcp[:-1]
        assert sol.longestCommonPrefix(strs) == lcp, strs

        nums = [rng.choice([0, 1, 3, 30, 34, 5, 9, 10, 100, 121, 12, 10**9]) for _ in range(rng.randint(1, 5))]
        best = max("".join(map(str, p)) for p in permutations(nums))  # equal lengths compare as numbers
        assert sol.largestNumber(nums) == (best.lstrip("0") or "0"), nums

        e = rand_str(rng, "ab", 1, 14)
        want_1047 = e
        while (nxt := want_1047.replace("aa", "").replace("bb", "")) != want_1047:
            want_1047 = nxt
        assert sol.removeDuplicates(e) == want_1047, e

        chars = list(rand_str(rng, "ab", 1, 30))
        want_443 = run_length(chars)
        n = sol.compress(chars)
        assert chars[:n] == want_443

    # 13: every numeral LeetCode allows
    for n in range(1, 4000):
        assert sol.romanToInt(int_to_roman(n)) == n


def test_string_large_inputs():
    rng = random.Random(2)
    sol = Solution()

    # 67 and 415 at 10^4 digits
    a = "1" + rand_str(rng, "01", 9999, 9999)
    b = "1" + rand_str(rng, "01", 9999, 9999)
    assert sol.addBinary(a, b) == bin(int(a, 2) + int(b, 2))[2:]
    assert sol.addBinary("1" * 10000, "1") == "1" + "0" * 10000
    c = "9" + rand_str(rng, "0123456789", 9999, 9999)
    # int() refuses strings past 4300 digits (3.11+), so decimal adds them
    with localcontext() as ctx:
        ctx.prec = 10010
        assert sol.addStrings(c, c) == str(Decimal(c) + Decimal(c))
    assert sol.addStrings("9" * 10000, "1") == "1" + "0" * 10000

    # 409 at 2000
    for method in PALINDROME_METHODS:
        assert getattr(sol, method)("ab" * 1000) == 2000, method
        assert getattr(sol, method)("ab" * 999 + "cd") == 1997, method  # 998 + 998 + 1

    # 49: 10^4 strings of 100 letters, in 3 anagram groups
    strs = [("abc"[i % 3] + "xyz") * 25 for i in range(10000)]
    assert len(sol.groupAnagrams(strs)) == 3

    # 125 at 2·10^5
    half = rand_str(rng, "abc,: 1", 100000, 100000)
    assert sol.isPalindrome(half + half[::-1])
    assert not sol.isPalindrome(half + "x" + half[::-1] + "y")
    assert sol.isPalindromeTwoPointers(half + half[::-1])
    assert not sol.isPalindromeTwoPointers(half + "x" + half[::-1] + "y")

    # 680 at 10^5: p is a palindrome; one extra letter on either side of the
    # first mismatch is fixable, extra letters at both ends are not
    p = "a" * 49999 + "b" + "a" * 49999
    assert sol.validPalindrome(p[:1] + "c" + p[1:])
    assert sol.validPalindrome(p[:-1] + "c" + p[-1:])
    assert not sol.validPalindrome("x" + p[2:] + "y")

    # 1216 at 1000, either side of the answer, checked against the LCS method
    s = rand_str(rng, "abcdefghijklmnopqrstuvwxyz", 1000, 1000)
    need = min_deletions_by_lcs(s)
    assert not sol.isValidPalindrome(s, need - 1)
    assert sol.isValidPalindrome(s, need)

    # 14: 200 strings of 200 letters sharing 199
    common = "q" * 199
    assert sol.longestCommonPrefix([common + chr(ord("a") + i % 26) for i in range(200)]) == common

    # 179 at 100 numbers
    assert sol.largestNumber([9, 0] * 50) == "9" * 50 + "0" * 50

    # 1047 at 10^5: a palindrome with no adjacent pair cascades to nothing
    ab = "ab" * 25000
    assert sol.removeDuplicates(ab + ab[::-1]) == ""

    # 443 at 2000
    chars = list("a" * 1000 + "b" * 999 + "c")
    n = sol.compress(chars)
    assert "".join(chars[:n]) == "a1000b999c"
