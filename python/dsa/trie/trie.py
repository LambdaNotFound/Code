"""
LeetCode trie problems: implement trie (prefix tree), design add and
search words data structure

translated from go/dsa/trie/trie.go
"""

"""
208. Implement Trie (Prefix Tree)

Implement a trie with insert(word), search(word), which says whether
word was inserted, and startsWith(prefix), which says whether any
inserted word starts with prefix.

Each node maps a letter to the child for that letter and marks whether
a word ends there. All three methods walk down from the root a letter
at a time: insert creates missing children, search and startsWith stop
at the first missing one. search also needs the end-of-word mark at
the last node; startsWith needs only the path.

Time: O(L) per call, L = len(word)
Space: O(total letters inserted)
translated from go/dsa/trie/trie.go
"""


class Trie:
    def __init__(self):
        self.nodes: dict[str, Trie] = {}
        self.end_of_word = False

    def insert(self, word: str) -> None:
        node = self
        for c in word:
            if c not in node.nodes:
                node.nodes[c] = Trie()
            node = node.nodes[c]
        node.end_of_word = True

    def search(self, word: str) -> bool:
        node = self
        for c in word:
            if c not in node.nodes:
                return False
            node = node.nodes[c]
        return node.end_of_word

    def startsWith(self, prefix: str) -> bool:
        node = self
        for c in prefix:
            if c not in node.nodes:
                return False
            node = node.nodes[c]
        return True


"""
211. Design Add and Search Words Data Structure

bool search(word) Returns true if there is any string in the data structure that matches word or false otherwise.
word may contain dots '.' where dots can be matched with any letter.

A trie as in 208. A letter follows its one child; a '.' tries the rest
of the pattern from every child, recursively, and matches if any does.

Time: addWord O(L); search O(L) without dots, O(26^d · L) with d dots
(LeetCode allows at most 2)
Space: O(total letters added)
translated from go/dsa/trie/trie.go
"""


class WordDictionary:
    def __init__(self):
        self.nodes: dict[str, WordDictionary] = {}
        self.end_of_word = False

    def addWord(self, word: str) -> None:
        node = self
        for c in word:
            if c not in node.nodes:
                node.nodes[c] = WordDictionary()
            node = node.nodes[c]
        node.end_of_word = True

    def search(self, word: str) -> bool:
        node = self
        for i, c in enumerate(word):
            if c == ".":
                # wildcard — explore ALL children recursively
                return any(child.search(word[i + 1:]) for child in node.nodes.values())
            # regular character — follow single path
            if c not in node.nodes:
                return False
            node = node.nodes[c]
        return node.end_of_word
