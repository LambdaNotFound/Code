"""
LeetCode 30 substring with concatenation of all words

translated from go/dsa/sliding_window/concatenation_of_all_words.go
"""

from collections import Counter


class Solution:
    """
    30. Substring with Concatenation of All Words

    All words have the same length. Return the start of every substring of
    s that is the words in some order, each used once.

    Input: s = "barfoothefoobarman", words = ["foo","bar"]

    Output: [0,9]

    A match starts at an offset 0..word_len-1 plus a multiple of word_len,
    so run one window per offset that moves a whole word at a time.
    window_freq[w] counts the copies of w still missing (below zero for
    extras), and needed is how many words are missing in all, so the
    window matches when needed is 0.

    window always = len(words) words wide
    right adds:  s[i : i+word_len]
    left drops:  s[i-window_len : i-window_len+word_len]  (only once window is full)

    Time: O(word_len × (n + W)), W = len(words): word_len offsets, each
        walking s a word at a time, hashing a word_len-long word per step
    Space: O(W × word_len) for the counts
    translated from go/dsa/sliding_window/concatenation_of_all_words.go
    """

    def findSubstring(self, s: str, words: list[str]) -> list[int]:
        starts = []
        word_count = Counter(words)
        word_len, window_len = len(words[0]), len(words[0]) * len(words)

        for offset in range(word_len):
            needed = len(words)
            window_freq = word_count.copy()  # copy word_count for this offset's window

            for i in range(offset, len(s) - word_len + 1, word_len):
                # add incoming word on the right
                right_word = s[i : i + word_len]
                if window_freq[right_word] > 0:
                    needed -= 1
                window_freq[right_word] -= 1

                # remove outgoing word on the left (once window is full)
                drop_pos = i - window_len  # one word_len before the window's actual start
                if drop_pos >= offset:
                    left_word = s[drop_pos : drop_pos + word_len]
                    window_freq[left_word] += 1
                    if window_freq[left_word] > 0:
                        needed += 1

                if needed == 0:
                    starts.append(drop_pos + word_len)

        return starts
