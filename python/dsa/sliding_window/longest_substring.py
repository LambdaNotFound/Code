"""
LeetCode sliding window problems: longest substring with at least k
repeating characters, longest substring with at most k distinct characters

translated from go/dsa/sliding_window/longest_substring.go
"""

from collections import Counter


class Solution:
    """
    395. Longest Substring with At Least K Repeating Characters

    Return the length of the longest substring of s in which every
    character appears at least k times.

    A plain window can't tell when to shrink: adding a character can both
    help and hurt. So fix the number of distinct characters, unique_target,
    from 1 to 26, and for each run an ordinary window that shrinks whenever
    it holds more than unique_target kinds. A window counts when it has
    exactly unique_target kinds, all reaching k. The best substring has some
    number of kinds, and that pass's window, ending where it ends, holds at
    least it, so it is found.

    Time: O(26 × n) = O(n)
    Space: O(1) — fixed size array of 26 counts
    translated from go/dsa/sliding_window/longest_substring.go
    """

    def longestSubstring(self, s: str, k: int) -> int:
        max_len = 0
        # fix the number of unique characters in the window
        for unique_target in range(1, 27):
            freq = [0] * 26
            unique = 0      # distinct chars in window
            satisfying = 0  # chars with freq >= k
            left = 0

            for right, char in enumerate(s):
                # expand: add s[right]
                right_idx = ord(char) - ord("a")
                if freq[right_idx] == 0:
                    unique += 1
                freq[right_idx] += 1
                if freq[right_idx] == k:
                    satisfying += 1

                # shrink: too many unique chars in window
                while unique > unique_target:
                    left_idx = ord(s[left]) - ord("a")
                    if freq[left_idx] == k:
                        satisfying -= 1
                    freq[left_idx] -= 1
                    if freq[left_idx] == 0:
                        unique -= 1
                    left += 1

                # record: window has exactly unique_target chars, all satisfying
                if unique == unique_target and satisfying == unique_target:
                    max_len = max(max_len, right - left + 1)
        return max_len

    """
    340. Longest Substring with At Most K Distinct Characters

    Input: s = "eceba", k = 2
    Output: 3
    Explanation: T is "ece" which its length is 3.

    Input: s = "aa", k = 1
    Output: 2
    Explanation: T is "aa" which its length is 2.

    freq holds the window's characters; when a new one makes k+1 kinds,
    drop from the left until one kind's count reaches 0.

    Time: O(n) — both pointers move forward only
    Space: O(k) — the counter holds at most k+1 entries before shrinking
    translated from go/dsa/sliding_window/longest_substring.go
    """

    def lengthOfLongestSubstringKDistinct(self, s: str, k: int) -> int:
        freq = Counter()
        max_len = left = 0
        for right, char in enumerate(s):
            freq[char] += 1
            while len(freq) > k:
                freq[s[left]] -= 1
                if freq[s[left]] == 0:
                    del freq[s[left]]
                left += 1
            max_len = max(max_len, right - left + 1)
        return max_len
