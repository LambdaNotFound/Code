"""
Unit tests for sliding_window.py — LeetCode 3, 76, 424, 438, 209, 2933,
219 and 1004
"""

import bisect
import random
import string
from collections import Counter, defaultdict
from itertools import accumulate

import pytest

from dsa.sliding_window.sliding_window import Solution


@pytest.mark.parametrize("s, t, want", [
    # canonical example from the problem
    ("ADOBECODEBANC",  "ABC",  "BANC"),
    # t is a single char present in s
    ("a",              "a",    "a"),
    # t equals s exactly
    ("abc",            "abc",  "abc"),
    # t not present in s at all
    ("aa",             "b",    ""),
    # duplicate chars in t — window must contain enough copies
    ("AABC",           "AA",   "AA"),          # two A's at the start — exact match
    ("ABAC",           "AA",   "ABA"),         # shortest window with two A's: positions 0-2
    ("ADOBECODEBANC",  "AA",   "ADOBECODEBA"), # A's at 0 and 10 — spans whole prefix
    ("xyz",            "aa",   ""),            # char present but not enough copies
    # surplus chars in s — verify surplus is skipped while shrinking
    ("BBBBBBAABC",     "ABC",  "ABC"),   # tightest window is the rightmost ABC
    # t longer than s
    ("ab",             "abc",  ""),
    # empty s
    ("",               "a",    ""),
    # empty t
    ("abc",            "",     ""),
    # t has chars not in s
    ("xyz",            "a",    ""),
    # multiple valid windows of same length — leftmost is returned
    ("BCABC",          "ABC",  "BCA"),   # BCA (0-2) and CAB/ABC (2-4) tie at 3; BCA found first
    # answer is at the start of s
    ("ABCDE",          "AB",   "AB"),
    # from Test_minWindow in go/dsa/sliding_window/sliding_window_test.go
    ("a",              "aa",   ""),
    ("ABCDE",          "AA",   ""),
    ("AB",             "ABC",  ""),
])
def test_min_window(s, t, want):
    assert Solution().minWindow(s, t) == want


@pytest.mark.parametrize("s, want", [
    ("abcabcbb", 3),
    ("bbbbb", 1),
    ("pwwkew", 3),
    ("abc!@#abc", 6),
    ("", 0),
    ("你好世界", 4),  # Go's rune case: a str indexes characters already
])
def test_length_of_longest_substring(s, want):
    assert Solution().lengthOfLongestSubstring(s) == want


@pytest.mark.parametrize("s, k, want", [
    ("ABAB", 2, 4),
    ("AABABBA", 1, 4),
    ("AAAA", 0, 4),
    ("ABCD", 0, 1),
    ("A", 1, 1),
    ("ABCD", 4, 4),
])
def test_character_replacement(s, k, want):
    assert Solution().characterReplacement(s, k) == want


@pytest.mark.parametrize("s, p, want", [
    ("cbaebabacd", "abc", [0, 6]),
    ("abab", "ab", [0, 1, 2]),
    ("af", "be", []),
    ("ab", "abc", []),
    ("abc", "bca", [0]),
])
def test_find_anagrams(s, p, want):
    assert Solution().findAnagrams(s, p) == want


@pytest.mark.parametrize("target, nums, want", [
    (7, [2, 3, 1, 2, 4, 3], 2),
    (4, [1, 4, 4], 1),
    (11, [1, 1, 1, 1, 1, 1, 1, 1], 0),
])
def test_min_sub_array_len(target, nums, want):
    assert Solution().minSubArrayLen(target, nums) == want


@pytest.mark.parametrize("access_times, want", [
    ([["a", "0549"], ["b", "0457"], ["a", "0532"], ["a", "0621"], ["b", "0540"]], ["a"]),
    ([["a", "0800"], ["a", "1400"], ["a", "2000"]], []),
    # exactly an hour apart is not within the hour
    ([["a", "0100"], ["a", "0159"], ["a", "0200"]], []),
    ([["a", "0100"], ["a", "0159"], ["a", "0159"]], ["a"]),
    ([["a", "0100"], ["a", "0110"], ["a", "0120"], ["b", "0200"], ["b", "0210"], ["b", "0220"]], ["a", "b"]),
    ([["a", "0100"], ["a", "0110"]], []),
])
def test_find_high_access_employees(access_times, want):
    assert sorted(Solution().findHighAccessEmployees(access_times)) == want


@pytest.mark.parametrize("nums, k, want", [
    ([1, 2, 3, 1], 3, True),
    ([1, 0, 1, 1], 1, True),
    ([1, 2, 3, 1, 2, 3], 2, False),
    ([], 1, False),
    ([1], 0, False),
    ([1, 1], 0, False),
    ([1, 2, 1], 2, True),
    ([1, 2, 3, 1], 2, False),
])
def test_contains_nearby_duplicate(nums, k, want):
    assert Solution().containsNearbyDuplicate(nums, k) == want


@pytest.mark.parametrize("nums, k, want", [
    ([1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0], 2, 6),
    ([0, 0, 1, 1, 0, 0, 1, 1, 1, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1], 3, 10),
    ([1, 1, 1, 1], 0, 4),
    ([1, 0, 1, 1, 0], 0, 2),
    ([0, 1, 0, 1, 0], 3, 5),
    ([0], 1, 1),
])
def test_longest_ones(nums, k, want):
    assert Solution().longestOnes(nums, k) == want


# Brute-force checks and LeetCode-size inputs

def random_string(rng, n, alphabet):
    return "".join(rng.choice(alphabet) for _ in range(n))


def longest_unique_brute(s):
    """Scan forward from every start until a repeat."""
    best = 0
    for i in range(len(s)):
        seen = set()
        for c in s[i:]:
            if c in seen:
                break
            seen.add(c)
        best = max(best, len(seen))
    return best


def covers(window, t):
    have = Counter(window)
    return all(have[c] >= n for c, n in Counter(t).items())


def min_window_len_by_length(s, t):
    """Binary-search the shortest length L such that some fixed window of
    length L covers t; 0 if none does."""
    need = Counter(t)

    def covers_at(length):
        have, missing = Counter(), len(t)
        for i, c in enumerate(s):
            have[c] += 1
            if have[c] <= need[c]:
                missing -= 1
            if i >= length:
                old = s[i - length]
                if have[old] <= need[old]:
                    missing += 1
                have[old] -= 1
            if i >= length - 1 and missing == 0:
                return True
        return False

    if not covers_at(len(s)):
        return 0
    lo, hi = 1, len(s)
    while lo < hi:
        mid = (lo + hi) // 2
        if covers_at(mid):
            hi = mid
        else:
            lo = mid + 1
    return lo


def character_replacement_by_letter(s, k):
    """Try each letter as the one kept: the longest window with at most k others."""
    best = 0
    for keep in set(s):
        others = left = 0
        for right, c in enumerate(s):
            others += c != keep
            while others > k:
                others -= s[left] != keep
                left += 1
            best = max(best, right - left + 1)
    return best


def find_anagrams_fixed(s, p):
    """Slide a window exactly as long as p and compare 26 counts."""
    want, have, starts = [0] * 26, [0] * 26, []
    for c in p:
        want[ord(c) - 97] += 1
    for i, c in enumerate(s):
        have[ord(c) - 97] += 1
        if i >= len(p):
            have[ord(s[i - len(p)]) - 97] -= 1
        if i >= len(p) - 1 and have == want:
            starts.append(i - len(p) + 1)
    return starts


def min_sub_array_len_bisect(target, nums):
    """Binary-search prefix sums for each start."""
    prefix = [0, *accumulate(nums)]
    best = 0
    for i in range(len(nums)):
        j = bisect.bisect_left(prefix, prefix[i] + target)
        if j <= len(nums) and (best == 0 or j - i < best):
            best = j - i
    return best


def high_access_brute(access_times):
    """Convert to minutes and try every three accesses."""
    minutes = defaultdict(list)
    for name, hhmm in access_times:
        minutes[name].append(int(hhmm[:2]) * 60 + int(hhmm[2:]))
    return sorted(
        name for name, ts in minutes.items()
        if any(ts[a] <= ts[b] < ts[a] + 60 and ts[a] <= ts[c] < ts[a] + 60
               for a in range(len(ts)) for b in range(len(ts)) for c in range(len(ts))
               if len({a, b, c}) == 3)
    )


def longest_ones_bisect(nums, k):
    """Count zeros with prefix sums; binary-search the furthest left for each right."""
    zeros = [0, *accumulate(1 - x for x in nums)]
    best = 0
    for right in range(1, len(nums) + 1):
        left = bisect.bisect_left(zeros, zeros[right] - k, 0, right)
        best = max(best, right - left)
    return best


def test_sliding_window_matches_brute():
    rng = random.Random(3)
    sol = Solution()
    for _ in range(500):
        s = random_string(rng, rng.randrange(16), "abcd")
        k = rng.randrange(4)
        assert sol.lengthOfLongestSubstring(s) == longest_unique_brute(s), s

        # 76: the answer is unique on LeetCode; here ties can occur, so
        # check the length and that the window covers t
        t = random_string(rng, rng.randint(1, 4), "abcd")
        got = sol.minWindow(s, t)
        assert len(got) == min_window_len_by_length(s, t), (s, t)
        assert got == "" or (got in s and covers(got, t)), (s, t, got)

        upper = random_string(rng, rng.randrange(16), "ABC")
        assert sol.characterReplacement(upper, k) == character_replacement_by_letter(upper, k), (upper, k)

        p, text = random_string(rng, rng.randint(1, 4), "abc"), random_string(rng, rng.randrange(16), "abc")
        assert sol.findAnagrams(text, p) == find_anagrams_fixed(text, p), (text, p)

        nums, goal = [rng.randint(1, 5) for _ in range(rng.randrange(12))], rng.randint(1, 20)
        assert sol.minSubArrayLen(goal, nums) == min_sub_array_len_bisect(goal, nums), (nums, goal)

        access = [[rng.choice("xyz"), f"{rng.randrange(3):02d}{rng.randrange(60):02d}"] for _ in range(rng.randrange(10))]
        assert sorted(sol.findHighAccessEmployees(access)) == high_access_brute(access), access

        dup, gap = [rng.randrange(5) for _ in range(rng.randrange(10))], rng.randrange(5)
        nearby = any(dup[i] == dup[j] for i in range(len(dup)) for j in range(i + 1, min(len(dup), i + gap + 1)))
        assert sol.containsNearbyDuplicate(dup, gap) == nearby, (dup, gap)

        bits = [rng.randrange(2) for _ in range(rng.randrange(16))]
        assert sol.longestOnes(bits, k) == longest_ones_bisect(bits, k), (bits, k)


# LeetCode's limits: 3 has n <= 5*10^4; 76, 424, 209, 219 and 1004 have
# n <= 10^5; 438 has n <= 3*10^4; 2933 has at most 100 accesses.

def test_sliding_window_large_inputs():
    rng = random.Random(4)
    sol = Solution()
    printable = "".join(chr(c) for c in range(32, 127))

    s = random_string(rng, 50_000, printable)
    assert sol.lengthOfLongestSubstring(s) == longest_unique_brute(s)
    assert sol.lengthOfLongestSubstring((printable * 600)[:50_000]) == 95

    s = random_string(rng, 100_000, string.ascii_letters)
    t = random_string(rng, 200, string.ascii_letters)
    assert len(sol.minWindow(s, t)) == min_window_len_by_length(s, t)
    long = "a" * 50_000 + "x" + "a" * 10 + "y" + "a" * 49_988
    assert sol.minWindow(long, "xaay") == "x" + "a" * 10 + "y"

    s = random_string(rng, 100_000, "ABCDE")
    for k in (0, 5000):
        assert sol.characterReplacement(s, k) == character_replacement_by_letter(s, k), k

    s = random_string(rng, 30_000, "ab")
    assert sol.findAnagrams(s, "aabab") == find_anagrams_fixed(s, "aabab")

    nums = [rng.randint(1, 10_000) for _ in range(100_000)]
    for target in (1, 77_777, 10**9):
        assert sol.minSubArrayLen(target, nums) == min_sub_array_len_bisect(target, nums), target

    access = [[rng.choice("abcde"), f"{rng.randrange(24):02d}{rng.randrange(60):02d}"] for _ in range(100)]
    assert sorted(sol.findHighAccessEmployees(access)) == high_access_brute(access)

    # all distinct except one pair 777 apart
    nums = list(range(100_000))
    rng.shuffle(nums)
    nums[90_000] = nums[90_000 - 777]
    assert sol.containsNearbyDuplicate(nums, 777)
    assert not sol.containsNearbyDuplicate(nums, 776)

    bits = [rng.randrange(2) for _ in range(100_000)]
    for k in (0, 10, 50_000):
        assert sol.longestOnes(bits, k) == longest_ones_bisect(bits, k), k
