"""
LeetCode hash table problems: two sum, ransom note, valid anagram, and a
digit-count encoding

translated from go/dsa/hash_table/hashmap.go
"""

from collections import Counter


class Solution:
    """
    1. Two Sum

    one-pass, to avoid using same number twice: each number looks up its
    complement among the numbers before it, then joins them. LeetCode promises
    an answer; with none, the list comes back empty, where Go returns nil.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/hash_table/hashmap.go
    """

    def twoSum(self, nums: list[int], target: int) -> list[int]:
        complements: dict[int, int] = {}
        for i, num in enumerate(nums):
            complement = target - num
            if complement in complements:
                return [complements[complement], i]
            complements[num] = i
        return []

    """
    383. Ransom Note

    Return whether ransomNote can be built from magazine's letters, each used
    once. Count the magazine's letters, then spend one per letter of the note.

    Time: O(m + n)
    Space: O(k), effectively O(1) if ASCII

    Follow-up, not done here: if the magazine is massive and the note short,
    count the note's needs instead and stream the magazine, stopping as soon
    as every need is met.
    translated from go/dsa/hash_table/hashmap.go
    """

    def canConstruct(self, ransomNote: str, magazine: str) -> bool:
        supply = Counter(magazine)
        for ch in ransomNote:
            if supply[ch] > 0:
                supply[ch] -= 1
            else:
                return False
        return True

    """
    242. Valid Anagram

    Input: s = "anagram", t = "nagaram"
    Output: true

    Count s's characters, take away t's, and every count must end at zero.

    Time: O(n)
    Space: O(k) for k distinct characters
    translated from go/dsa/hash_table/hashmap.go
    """

    def isAnagram(self, s: str, t: str) -> bool:
        needs = Counter(s)

        for ch in t:
            needs[ch] -= 1

        return all(v == 0 for v in needs.values())


def encode(s: str) -> str:
    """
    Encode a code into a new string where, for each digit d at index i, "nd"
    is appended, n being the number of occurrences of d from index i on.
    Not a LeetCode problem.

    Input String: "13612344"
    Expected Output: "2123161112132414"

    Count every digit first; each one then writes its count from here on and
    spends one. str.join builds the result once, where += would copy it on
    every append.

    Time: O(n)
    Space: O(n) for the output
    translated from go/dsa/hash_table/hashmap.go (encode)
    """
    left = Counter(s)
    parts = []
    for ch in s:
        parts.append(f"{left[ch]}{ch}")
        left[ch] -= 1
    return "".join(parts)
