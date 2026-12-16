"""Two-index window: right always advances, left advances only to restore
the window's condition, so each index enters and leaves once: O(n).

It needs a condition that stays true as the window shrinks (or as it grows);
negative numbers in a sum break that, see prefix_sum and mono_queue. Lines
marked SLOT change from problem to problem.
"""

from collections import Counter


def longest_k_distinct(s: str, k: int) -> int:
    """Longest substring with at most k distinct chars: shrink, then record. 340, 159, 3, 424.

    >>> longest_k_distinct("eceba", 2), longest_k_distinct("aa", 1), longest_k_distinct("abc", 0)
    (3, 2, 0)
    """
    count: Counter[str] = Counter()
    best = left = 0
    for right, ch in enumerate(s):
        count[ch] += 1
        while len(count) > k:  # SLOT: window invalid
            count[s[left]] -= 1
            if count[s[left]] == 0:
                del count[s[left]]  # len(count) is the number of distinct chars
            left += 1
        best = max(best, right - left + 1)  # longest: record after shrinking
    return best


def min_sub_array_len(target: int, nums: list[int]) -> int:
    """Shortest subarray with sum >= target, positives only: record while shrinking. 209.

    >>> min_sub_array_len(7, [2, 3, 1, 2, 4, 3]), min_sub_array_len(4, [1, 4, 4]), min_sub_array_len(11, [1, 1, 1, 1])
    (2, 1, 0)
    """
    best, total, left = len(nums) + 1, 0, 0
    for right, x in enumerate(nums):
        total += x
        while total >= target:  # SLOT: window valid
            best = min(best, right - left + 1)  # shortest: record while shrinking
            total -= nums[left]
            left += 1
    return best if best <= len(nums) else 0


def min_window(s: str, t: str) -> str:
    """Shortest substring of s holding all of t with multiplicity. 76, 727.

    >>> min_window("ADOBECODEBANC", "ABC"), min_window("a", "a"), min_window("a", "aa")
    ('BANC', 'a', '')
    """
    need = Counter(t)  # how many more of each char the window needs; < 0 is surplus
    missing = len(t)
    start, best, left = 0, len(s) + 1, 0
    for right, ch in enumerate(s):
        if need[ch] > 0:
            missing -= 1
        need[ch] -= 1
        while missing == 0:
            if right - left + 1 < best:
                start, best = left, right - left + 1
            need[s[left]] += 1
            if need[s[left]] > 0:  # gave up a char the window needed
                missing += 1
            left += 1
    return s[start : start + best] if best <= len(s) else ""


def find_anagrams(s: str, p: str) -> list[int]:
    """Start indices of anagrams of p in s: a fixed window of len(p). 438, 567.

    >>> find_anagrams("cbaebabacd", "abc"), find_anagrams("abab", "ab"), find_anagrams("a", "ab")
    ([0, 6], [0, 1, 2], [])
    """
    want = [0] * 26
    for ch in p:
        want[ord(ch) - ord("a")] += 1
    window = [0] * 26
    out = []
    for i, ch in enumerate(s):
        window[ord(ch) - ord("a")] += 1
        if i >= len(p):
            window[ord(s[i - len(p)]) - ord("a")] -= 1
        if window == want:  # SLOT: what a full window must satisfy
            out.append(i - len(p) + 1)
    return out
