"""
LeetCode design problems: shortest word distance

translated from go/dsa/design/word_distance.go
"""

"""
244. Shortest Word Distance II
Design a data structure that will be initialized with a string array, and then it should answer queries of the shortest distance between two different words.
Implement the WordDistance class:

WordDistance(String[] wordsDict) initializes the object with the string array
int shortest(String word1, String word2) returns the shortest distance between the two words in the array

Index each word's positions once; a query merges the two sorted position
lists with two pointers, always advancing the smaller position.

Time: constructor O(n); shortest O(a + b) for the a and b positions of the two words
Space: O(n)
translated from go/dsa/design/word_distance.go
"""


class WordDistance:
    def __init__(self, wordsDict: list[str]):
        self.word_index: dict[str, list[int]] = {}
        for i, word in enumerate(wordsDict):
            self.word_index.setdefault(word, []).append(i)

    def shortest(self, word1: str, word2: str) -> int:
        list1, list2 = self.word_index[word1], self.word_index[word2]
        i = j = 0
        min_dist = float("inf")
        while i < len(list1) and j < len(list2):
            a, b = list1[i], list2[j]
            min_dist = min(min_dist, abs(a - b))
            if a > b:
                j += 1
            else:
                i += 1
        return int(min_dist)
