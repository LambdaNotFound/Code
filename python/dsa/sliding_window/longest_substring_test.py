"""
Unit tests for longest_substring.py — LeetCode 395 and 340
"""

import random
import string

import pytest

from dsa.sliding_window.longest_substring import Solution


@pytest.mark.parametrize("s, k, want", [
    ("aaabb", 3, 3),
    ("ababbc", 2, 5),
    ("aaabbb", 1, 6),
    ("abcdef", 2, 0),
    ("", 1, 0),
    ("aaaa", 4, 4),
    ("aaa", 4, 0),
    ("ababacb", 3, 0),
    (string.ascii_lowercase, 1, 26),  # needs the 26-kind pass
])
def test_longest_substring(s, k, want):
    assert Solution().longestSubstring(s, k) == want


@pytest.mark.parametrize("s, k, want", [
    ("eceba", 2, 3),
    ("aa", 1, 2),
    ("a", 1, 1),
    ("a", 2, 1),
    ("", 2, 0),
    ("abc", 0, 0),
    ("abc", 10, 3),
    ("abcadcacacaca", 3, 11),
    ("abaccc", 2, 4),
    ("aaaaabbbbbccccc", 2, 10),
    ("abcabcabc", 2, 2),
    ("abababababab", 2, 12),
])
def test_length_of_longest_substring_k_distinct(s, k, want):
    assert Solution().lengthOfLongestSubstringKDistinct(s, k) == want


def longest_substring_divide(s, k):
    """Split s at every character that appears fewer than k times in it,
    since no valid substring can hold one."""
    counts = {c: s.count(c) for c in set(s)}
    rare = {c for c, n in counts.items() if n < k}
    if not rare:
        return len(s)
    parts, part = [], []
    for c in s:
        if c in rare:
            parts.append("".join(part))
            part = []
        else:
            part.append(c)
    parts.append("".join(part))
    return max(longest_substring_divide(p, k) for p in parts)


def k_distinct_brute(s, k):
    """Scan forward from every start until k+1 kinds appear."""
    best = 0
    for i in range(len(s)):
        kinds = set()
        j = i
        while j < len(s) and (s[j] in kinds or len(kinds) < k):
            kinds.add(s[j])
            j += 1
        best = max(best, j - i)
    return best


def test_matches_brute():
    rng = random.Random(395)
    for _ in range(500):
        s = "".join(rng.choice("abcd") for _ in range(rng.randrange(16)))
        k = rng.randint(1, 3)
        assert Solution().longestSubstring(s, k) == longest_substring_divide(s, k), (s, k)
        k = rng.randrange(4)
        assert Solution().lengthOfLongestSubstringKDistinct(s, k) == k_distinct_brute(s, k), (s, k)


def test_large_inputs():
    # LeetCode's limits: 395 has n <= 10^4 and k <= 10^5; 340 has n <= 5*10^4
    rng = random.Random(340)
    s = "".join(rng.choice("abcde") for _ in range(10_000))
    for k in (1, 3, 2000, 100_000):
        assert Solution().longestSubstring(s, k) == longest_substring_divide(s, k), k
    s = "".join(rng.choice("abcde") for _ in range(50_000))
    for k in (0, 1, 3):
        assert Solution().lengthOfLongestSubstringKDistinct(s, k) == k_distinct_brute(s, k), k
    assert Solution().lengthOfLongestSubstringKDistinct("ab" * 25_000, 2) == 50_000
