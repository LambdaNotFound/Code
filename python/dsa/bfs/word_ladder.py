from collections import deque
from string import ascii_lowercase


class Solution:
    """
    127. Word Ladder

    BFS over words that differ by one letter. Trying all 26 letters in each
    position costs O(26 * L) lookups per word, however long the list is. Each
    word is removed from the set when it is found, so it is queued only once.

    Time: O(N * 26 * L^2) (building each word is O(L)) Space: O(N * L)
    translated from go/dsa/bfs/word_ladder.go
    """

    def ladderLength(self, beginWord: str, endWord: str, wordList: list[str]) -> int:
        words = set(wordList)
        words.discard(beginWord)  # already visited
        queue = deque([(beginWord, 1)])

        while queue:
            word, length = queue.popleft()
            if word == endWord:
                return length

            for i in range(len(word)):
                for ch in ascii_lowercase:
                    next_word = word[:i] + ch + word[i + 1:]
                    if next_word in words:
                        words.remove(next_word)
                        queue.append((next_word, length + 1))
        return 0
