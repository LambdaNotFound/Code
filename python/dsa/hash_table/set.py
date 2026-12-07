"""
LeetCode hash table problems: longest consecutive sequence, contains duplicate

translated from go/dsa/hash_table/set.go
"""


class Solution:
    """
    128. Longest Consecutive Sequence

    Hash Set: only a number with no num - 1 in the set starts a run, so each
    run is walked once, from its start, and every number is visited a constant
    number of times overall.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/hash_table/set.go
    """

    def longestConsecutive(self, nums: list[int]) -> int:
        num_set = set(nums)
        longest = 0
        for num in num_set:
            if num - 1 in num_set:
                continue  # only start a run from its smallest number
            length = 1
            while num + length in num_set:
                length += 1
            longest = max(longest, length)
        return longest

    """
    217. Contains Duplicate

    Go stops at the first repeat; comparing the set's size to the list's
    builds the whole set, but in one C-speed call.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/hash_table/set.go
    """

    def containsDuplicate(self, nums: list[int]) -> bool:
        return len(set(nums)) < len(nums)
