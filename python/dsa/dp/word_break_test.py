"""
Unit tests for word_break.py — LeetCode 139: Word Break, 140: Word Break II,
and the no-reuse follow-up
"""

import random

import pytest

from dsa.dp.word_break import Solution


@pytest.mark.parametrize("s, wordDict, want", [
    # LeetCode examples
    (
        "catsanddog",
        ["cat", "cats", "and", "sand", "dog"],
        ["cats and dog", "cat sand dog"],
    ),
    (
        "pineapplepenapple",
        ["apple", "pen", "applepen", "pine", "pineapple"],
        ["pine apple pen apple", "pineapple pen apple", "pine applepen apple"],
    ),
    (
        "catsandog",
        ["cats", "dog", "sand", "and", "cat"],
        [],
    ),

    # Single word that is itself in the dict
    ("apple", ["apple"], ["apple"]),

    # Word reused multiple times
    ("aaa", ["a", "aa"], ["a a a", "a aa", "aa a"]),

    # No valid segmentation
    ("abc", ["a", "b"], []),

    # Empty-ish: single character not in dict
    ("z", ["a"], []),

    # Single character in dict
    ("a", ["a"], ["a"]),
])
def test_wordBreak(s, wordDict, want):
    result = Solution().wordBreak2(s, wordDict)
    assert sorted(result) == sorted(want)


BREAK = ["wordBreak", "wordBreakCharIndex", "wordBreakTrie"]


@pytest.mark.parametrize("method", BREAK)
@pytest.mark.parametrize("s, wordDict, want", [
    # same cases as Test_wordBreak in go/dsa/dp/word_break_test.go
    ("leetcode",      ["leet", "code"],                       True),
    ("applepenapple", ["apple", "pen"],                       True),
    ("catsandog",     ["cats", "dog", "sand", "and", "cat"],  False),
    ("hello",         ["hello"],                              True),
    ("hello",         ["world"],                              False),
    ("aaaa",          ["a", "aa"],                            True),
    ("appleapple",    ["apple"],                              True),
    ("aaab",          ["a", "aa", "aaa"],                     False),
    ("ab",            ["a", "b"],                             True),
])
def test_wordBreak139(method, s, wordDict, want):
    assert getattr(Solution(), method)(s, wordDict) is want


def test_wordBreak_versions_agree():
    rng = random.Random(139)
    for _ in range(300):
        words = ["".join(rng.choice("ab") for _ in range(rng.randint(1, 3))) for _ in range(rng.randint(1, 4))]
        s = "".join(rng.choice("ab") for _ in range(rng.randint(1, 12)))
        want = Solution().wordBreak(s, words)
        for method in BREAK:
            assert getattr(Solution(), method)(s, words) is want, (method, s, words)
        # 140 lists sentences exactly when 139 says one exists
        assert bool(Solution().wordBreak2(s, words)) is want, (s, words)


@pytest.mark.parametrize("method", BREAK)
def test_wordBreak_worst_case(method):
    # LeetCode's longest string, 300 characters: a's ending in a b that no
    # word covers, with words of every length up to 10
    words = ["a" * k for k in range(1, 11)]
    assert getattr(Solution(), method)("a" * 299 + "b", words) is False
    assert getattr(Solution(), method)("a" * 299, words) is True


FOLLOW_UP = ["back", "end", "backe", "front", "start", "back", "nds", "backend"]


@pytest.mark.parametrize("s, words, want", [
    # same cases as Test_wordBreakNoReuse in go/dsa/dp/word_break_test.go
    ("leetcode",   ["leet", "code"],                       True),
    ("catsandog",  ["cats", "dog", "sand", "and", "cat"],  False),
    ("hello",      ["hello"],                              True),
    ("hello",      ["world"],                              False),
    ("appleapple", ["apple"],                              False),  # one "apple" only
    ("appleapple", ["apple", "apple"],                     True),
    ("abba",       ["ab", "a", "abb"],                     True),   # "abb" + "a"
    ("backback",   ["back"],                               False),
    ("backback",   FOLLOW_UP,                              True),   # "back" is listed twice
    ("frontend",   FOLLOW_UP,                              True),
    ("backwards",  FOLLOW_UP,                              False),
    ("backend",    FOLLOW_UP,                              True),
])
def test_wordBreakNoReuse(s, words, want):
    assert Solution().wordBreakNoReuse(s, words) is want

