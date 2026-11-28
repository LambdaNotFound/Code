from collections import defaultdict


class Solution:
    """
    49. Group Anagrams

    Anagrams sort to the same string, so the sorted string keys the group.
    Time: O(n * k log k) for n strings of length up to k, Space: O(n * k)
    translated from go/dsa/string/string.go
    """
    def groupAnagrams(self, strs: list[str]) -> list[list[str]]:
        anagrams: defaultdict[str, list[str]] = defaultdict(list)
        for s in strs:
            anagrams[''.join(sorted(s))].append(s)
        return list(anagrams.values())
