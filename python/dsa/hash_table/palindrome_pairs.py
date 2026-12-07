"""
LeetCode hash table problems: palindrome pairs

translated from go/dsa/hash_table/palindrome_pairs.go
"""


class Solution:
    """
    336. Palindrome Pairs

    Case 1: If s1 is a blank string,
       then for any string that is palindrome s2, s1+s2 and s2+s1 are palindrome. <= "" + a, a + ""

    Case 2: If s2 is the reversing string of s1,
       then s1+s2 and s2+s1 are palindrome. <= abc + cba, cba + abc

    Case 3: If s1[0:cut] is palindrome and there exists s2 is the reversing string of s1[cut:],
       then s2+s1 is palindrome. <= fed + abadef

    Case 4: If s1[cut:] is palindrome and there exists s2 is the reversing string of s1[0:cut],
       then s1+s2 is palindrome. <= abcded + cba

    reversed_index maps each word's reverse to its index, so each case is one
    lookup; a slice s[::-1] reverses and compares.

    Time: O(n × k²), k the longest word
    Space: O(n × k) for the map
    translated from go/dsa/hash_table/palindrome_pairs.go
    """

    def palindromePairs(self, words: list[str]) -> list[list[int]]:
        reversed_index = {word[::-1]: i for i, word in enumerate(words)}

        def is_palindrome(s: str) -> bool:
            return s == s[::-1]

        pairs = []
        for i, word in enumerate(words):
            blank = reversed_index.get("")
            if is_palindrome(word) and blank is not None and blank != i:
                pairs += [[i, blank], [blank, i]]  # case 1

            mirror = reversed_index.get(word)
            if mirror is not None and mirror != i:
                pairs.append([i, mirror])  # case 2, once from each side

            for cut in range(1, len(word)):
                prefix, suffix = word[:cut], word[cut:]
                j = reversed_index.get(suffix)
                if j is not None and j != i and is_palindrome(prefix):
                    pairs.append([j, i])  # case 3
                j = reversed_index.get(prefix)
                if j is not None and j != i and is_palindrome(suffix):
                    pairs.append([i, j])  # case 4
        return pairs
