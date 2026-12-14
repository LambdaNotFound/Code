"""
LeetCode sliding window problems: longest substring without repeating
characters, minimum window substring, longest repeating character
replacement, find all anagrams in a string, minimum size subarray sum,
high-access employees, contains duplicate II, max consecutive ones III

translated from go/dsa/sliding_window/sliding_window.go
"""

import math
from collections import Counter, defaultdict


class Solution:
    """
    3. Longest Substring Without Repeating Characters

    Find the length of the longest substring of s with no repeated
    character.

    Grow the window [left, right] one character at a time, counting each
    character in freq. When the new character's count reaches 2, move left
    past its earlier copy: the window is repeat-free again, and any longer
    window ending at right would hold the repeat.

    Go adds a rune version for multi-byte text; a Python str already
    indexes characters, so this one covers both.

    Time: O(n), each pointer moves forward only
    Space: O(1) — bounded by alphabet size, not input length
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def lengthOfLongestSubstring(self, s: str) -> int:
        freq = Counter()
        max_len = left = 0
        for right, char in enumerate(s):
            freq[char] += 1
            while freq[char] > 1:
                freq[s[left]] -= 1
                left += 1
            max_len = max(max_len, right - left + 1)
        return max_len

    """
    76. Minimum Window Substring

    Return the shortest substring of s that contains every character of t,
    duplicates included, or "" if there is none.

    freq[c] counts the copies of c the window still needs; it goes below
    zero for surplus copies and for characters t doesn't have. needed is
    the total still missing. Grow right; once needed is 0, drop surplus
    from the left, record the window, then drop one required character so
    the window falls short again, and keep growing.

    Time: O(n + m) where n = len(s) and m = len(t)
    Space: O(1), one count per character of the alphabet
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def minWindow(self, s: str, t: str) -> str:
        if not s or not t:
            return ""

        freq = Counter(t)  # how many of each char the window still needs
        needed = len(t)  # total chars still needed, duplicates included
        left = 0
        min_len, result = float("inf"), ""

        for right in range(len(s)):
            char = s[right]
            freq[char] -= 1
            if freq[char] >= 0:
                needed -= 1

            while needed == 0:
                while freq[s[left]] < 0:
                    freq[s[left]] += 1
                    left += 1

                if right - left + 1 < min_len:
                    min_len = right - left + 1
                    result = s[left : right + 1]

                freq[s[left]] += 1
                needed += 1
                left += 1

        return result

    """
    424. Longest Repeating Character Replacement

    You are given a string s and an integer k. You can choose any character of the string and
    change it to any other uppercase English character. You can perform this operation at most k times.
    Return the length of the longest substring of one repeated letter you
    can get.

    Input:  "AABABBA", 1,
    Output: 4

    A window is valid when its length minus its most frequent letter's
    count is at most k. The window never shrinks: when it turns invalid it
    slides one step right, keeping its length, since only a longer valid
    window can beat the best so far. So max_freq never has to come down: a
    stale max_freq only keeps the window at a length already reached, and
    growing past it takes a letter count above the old max_freq.

    Time: O(n)
    Space: O(1), 26 counts
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def characterReplacement(self, s: str, k: int) -> int:
        freq = Counter()
        max_freq = max_len = left = 0
        for right, char in enumerate(s):
            freq[char] += 1
            max_freq = max(max_freq, freq[char])

            # window is invalid: shrink by exactly one step
            if right - left + 1 > k + max_freq:
                freq[s[left]] -= 1
                left += 1

            max_len = max(max_len, right - left + 1)
        return max_len

    """
    438. Find All Anagrams in a String

    Given two strings s and p, return an array of all the start
    indices of p's anagrams in s.

    freq counts the characters of p the window hasn't used. Add s[right];
    if that overdraws its count, drop characters from the left until it
    doesn't, so the window is always part of an anagram of p. A window as
    long as p is then a whole anagram: record its start and drop its first
    character.

    Time: O(n + m) where n = len(s) and m = len(p)
    Space: O(1), one count per character of the alphabet
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def findAnagrams(self, s: str, p: str) -> list[int]:
        freq = Counter(p)  # tracks char within the window
        res = []
        left = 0
        for right, char in enumerate(s):
            freq[char] -= 1
            # shrink until window is valid again
            while freq[char] < 0:
                freq[s[left]] += 1
                left += 1
            if right - left + 1 == len(p):
                res.append(left)
                freq[s[left]] += 1
                left += 1
        return res

    """
    209. Minimum Size Subarray Sum

    Return the minimal length of a subarray of the positive nums whose sum
    is at least target, or 0 if there is none.

    Every number is positive, so growing the window only raises its sum and
    shrinking only lowers it. Grow right; while the sum reaches target,
    record the length and shrink from the left.

    Time: O(n), each pointer moves forward only
    Space: O(1)
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def minSubArrayLen(self, target: int, nums: list[int]) -> int:
        min_len, total, left = math.inf, 0, 0
        for right, num in enumerate(nums):
            total += num

            while total >= target:
                min_len = min(min_len, right - left + 1)

                total -= nums[left]
                left += 1

        return 0 if min_len == math.inf else min_len

    """
    2933. High-Access Employees

    An employee is high-access if they used the system three or more times
    within one hour; times exactly an hour apart don't count. Return them in
    any order. Times are "HHMM" strings within one day.

    Input: access_times = [["a","0549"],["b","0457"],["a","0532"],["a","0621"],["b","0540"]]
    Output: ["a"]
    Explanation: "a" has three access times in the one-hour period of [05:32, 06:31] which are 05:32, 05:49, and 06:21.
    But "b" does not have more than two access times at all.
    So the answer is ["a"].

    Sort each employee's times: three accesses fit in an hour exactly when
    some window of three sorted times, times[i+2] - times[i], spans under an
    hour. As HHMM integers, under an hour is a difference below 100: within
    one hour both differences are the minutes; an hour later, both tests
    hold exactly when the minutes went down; two hours or more, neither does.

    Time: O(n log n) for the sorts
    Space: O(n)
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def findHighAccessEmployees(self, access_times: list[list[str]]) -> list[str]:
        # group and parse access times by employee name
        times_by_employee = defaultdict(list)
        for name, time in access_times:
            times_by_employee[name].append(int(time))

        high_access = []
        for name, times in times_by_employee.items():
            times.sort()
            # sliding window of size 3 — check if 3 accesses fit within 1 hour
            if any(times[i + 2] - times[i] < 100 for i in range(len(times) - 2)):
                high_access.append(name)
        return high_access

    """
    219. Contains Duplicate II

    Return whether two equal values sit at most k positions apart.

    Remember where each value was last seen: of the earlier copies, only
    the nearest can be within k.

    Time: O(n)
    Space: O(n) for last_seen_at
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def containsNearbyDuplicate(self, nums: list[int], k: int) -> bool:
        last_seen_at = {}
        for i, num in enumerate(nums):
            if num in last_seen_at and i - last_seen_at[num] <= k:
                return True
            last_seen_at[num] = i
        return False

    """
    1004. Max Consecutive Ones III

    Given a binary array nums and an integer k, return the longest run of
    1s possible after flipping at most k 0s.

    Input: nums = [1,1,1,0,0,0,1,1,1,1,0], k = 2
    Output: 6

    count is the flips the window has left. As in 424, the window never
    shrinks: when a 0 overdraws count, the window slides one step right,
    taking back left's flip if left was a 0, so its length stays the best
    found so far.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/sliding_window/sliding_window.go
    """

    def longestOnes(self, nums: list[int], k: int) -> int:
        left = max_len = 0
        count = k
        for right, num in enumerate(nums):
            if num == 0:
                count -= 1
            if count < 0:
                if nums[left] == 0:
                    count += 1
                left += 1
            max_len = max(max_len, right - left + 1)
        return max_len
