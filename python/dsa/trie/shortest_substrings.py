"""
LeetCode 3076. Shortest Uncommon Substring in an Array

translated from go/dsa/trie/shortest_substrings.go
"""


class Solution:
    """
    3076. Shortest Uncommon Substring in an Array

    You are given an array arr of size n consisting of non-empty strings.

    Find a string array answer of size n such that:

    answer[i] is the shortest substring of arr[i] that does not occur as a substring in any other string in arr.
    If multiple such substrings exist, answer[i] should be the lexicographically smallest.
    And if no such substring exists, answer[i] should be an empty string.

    Return the array answer.

    Put every substring of every string into one trie, walking from each
    start, and count at each node how many different strings reach it;
    last_seen keeps one string from counting twice. A node with count 1 is
    a substring of only one string. Then, for each string, walk from each
    start and stop at the first node with count 1: the shortest unique
    substring from that start. Keep the shortest of those, the smaller on
    a tie.

    Time: O(n·L²), n strings of at most L = 20 letters
    Space: O(n·L²) trie nodes
    translated from go/dsa/trie/shortest_substrings.go
    """

    class TrieNode:
        __slots__ = ("children", "count", "last_seen")

        def __init__(self):
            self.children: dict[str, Solution.TrieNode] = {}
            self.count = 0  # distinct strings with a substring reaching this node
            self.last_seen = -1  # index of last string that incremented count (dedup guard)

    def shortestSubstrings(self, arr: list[str]) -> list[str]:
        root = self.TrieNode()

        # Build: insert every substring of every string, walking from every
        # start, so that every root-to-node path is a substring.
        for str_idx, s in enumerate(arr):
            for start in range(len(s)):
                node = root
                for ch in s[start:]:
                    if ch not in node.children:
                        node.children[ch] = self.TrieNode()
                    node = node.children[ch]
                    # count each string once per node, e.g. "abcabc"
                    if node.last_seen != str_idx:
                        node.count += 1
                        node.last_seen = str_idx

        # Query: for each string, the shortest substring whose node has
        # count 1 (unique to this string), ties broken lexicographically.
        result = []
        for s in arr:
            best = ""
            for start in range(len(s)):
                node = root
                for end in range(start, len(s)):
                    node = node.children[s[end]]  # built from this string
                    if node.count == 1:
                        candidate = s[start:end + 1]
                        if not best or (len(candidate), candidate) < (len(best), best):
                            best = candidate
                        break  # longer extensions are still unique but can't be shorter
            result.append(best)
        return result
