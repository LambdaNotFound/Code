"""
LeetCode design problems: prefix and suffix search

translated from go/dsa/design/prefix_suffix_search.go
"""

"""
745. Prefix and Suffix Search

Design a special dictionary that searches the words in it by a prefix and a suffix.

Implement the WordFilter class:

WordFilter(string[] words) Initializes the object with the words in the dictionary.
f(string pref, string suff) Returns the index of the word in the dictionary,
which has the prefix pref and the suffix suff. If there is more than one valid index,
return the largest of them. If there is no such word in the dictionary, return -1.

Insert every pref + "#" + suff of every word into a trie, keeping the
largest index at the key's last node.

N words of length at most L give L² keys per word, each up to 2L+1 long.
Time: build O(N·L³), f O(L)
Space: O(N·L³) trie nodes
translated from go/dsa/design/prefix_suffix_search.go
"""


class _TrieNode:
    __slots__ = ("children", "max_index")

    def __init__(self) -> None:
        self.children: dict[str, _TrieNode] = {}
        self.max_index = -1


class WordFilter:
    def __init__(self, words: list[str]):
        self.root = _TrieNode()
        for idx, word in enumerate(words):
            for pref_len in range(1, len(word) + 1):
                for suf_len in range(1, len(word) + 1):
                    self._insert(word[:pref_len] + "#" + word[-suf_len:], idx)

    def _insert(self, key: str, idx: int) -> None:
        cur = self.root
        for c in key:
            cur = cur.children.setdefault(c, _TrieNode())
        # only store at terminal node — intermediate nodes must not be poisoned
        cur.max_index = max(cur.max_index, idx)

    def f(self, pref: str, suff: str) -> int:
        cur = self.root
        for c in pref + "#" + suff:
            cur = cur.children.get(c)
            if cur is None:
                return -1
        return cur.max_index


# WordFilterMap: the same pref#suff keys in a dict. f looks up a whole key and
# never a prefix of one, so the trie's shared paths buy nothing here; Go's
# measurement at LeetCode's limits was about 400 MB for the trie and 32 MB for
# a map.
# Time: build O(N·L³), f O(L)
# Space: O(N·L³) characters of keys
class WordFilterMap:
    def __init__(self, words: list[str]):
        self.index = {
            word[:pref_len] + "#" + word[-suf_len:]: idx  # later words overwrite
            for idx, word in enumerate(words)
            for pref_len in range(1, len(word) + 1)
            for suf_len in range(1, len(word) + 1)
        }

    def f(self, pref: str, suff: str) -> int:
        return self.index.get(pref + "#" + suff, -1)
