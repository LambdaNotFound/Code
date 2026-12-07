from collections import Counter
from typing import List
import heapq

from dsa.heap.top_k_frequent_words import Solution as WordsSolution

"""
347. Top K Frequent Elements
"""
class Solution:
    def topKFrequent(self, nums: List[int], k: int) -> List[int]:
        count = Counter(nums)

        heap: List[tuple[int, int]] = []
        for num, freq in count.items():
            heapq.heappush(heap, (freq, num))
            if len(heap) > k:
                heapq.heappop(heap)   # evict least frequent

        return [num for _, num in heap]
    
    def topKFrequentClaude(self, nums: List[int], k: int) -> List[int]:
        count = Counter(nums)
        return heapq.nlargest(k, count.keys(), key=lambda x: count[x])

    # topKFrequentMaxHeap: Go's topKFrequent. Push every value with its count
    # into a max-heap (counts negated) and pop k. O(n + m log m) time, O(m)
    # space: better when k is close to m.
    # translated from go/dsa/heap/top_k_frequent.go (topKFrequent)
    def topKFrequentMaxHeap(self, nums: List[int], k: int) -> List[int]:
        heap = [(-freq, num) for num, freq in Counter(nums).items()]
        heapq.heapify(heap)
        return [heapq.heappop(heap)[1] for _ in range(k)]


"""
Given a space-delimited string sentence and an integer k, output a list of the
k most frequent words in descending order. Not a LeetCode problem: words are
the letters of each space-separated token, with everything else stripped, and
ties go in alphabetical order, as in 692.

Example: "    a!@#b!@c    d#@!e!#@f!@    !@x#@yz    d!@#ef$#@!   x#@y!@z$   !@d$#e!f g$@h!i", 2 => ["def", "xyz"]

Clean each token with sanitize, drop the ones with no letters, and hand the
words to 692's solution.

Time: O(n + m log k), n the sentence's length and m the distinct words
Space: O(n)
translated from go/dsa/heap/top_k_frequent.go (topKFrequentWordsInSentence)
"""


def sanitize(word: str) -> str:
    """Keep a token's ASCII letters and drop everything else."""
    return "".join(ch for ch in word if ch.isascii() and ch.isalpha())


def top_k_frequent_words_in_sentence(sentence: str, k: int) -> List[str]:
    words = [word for word in map(sanitize, sentence.split()) if word]
    return WordsSolution().topKFrequent(words, k)

