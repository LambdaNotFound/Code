"""
LeetCode heap problems: top k frequent words

translated from go/dsa/heap/top_k_frequent_words.go
"""

import heapq
from collections import Counter


class Solution:
    """
    692. Top K Frequent Words

    Return the answer sorted by the frequency from highest to lowest.
    Sort the words with the same frequency by their lexicographical order.

    Count the words, then keep the k best. Go keeps a size-k min-heap whose
    worst word is on top and reverses at the end; heapq.nsmallest with the key
    (-count, word) keeps the same size-k heap and returns the k best already
    in order, highest count first and alphabetical on a tie.

    Time: O(n + m log k), m the distinct words
    Space: O(m)
    translated from go/dsa/heap/top_k_frequent_words.go
    """

    def topKFrequent(self, words: list[str], k: int) -> list[str]:
        count = Counter(words)
        return heapq.nsmallest(k, count, key=lambda word: (-count[word], word))
