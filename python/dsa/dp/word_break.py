from collections import Counter
from typing import List


class Solution:
    """
    140. Word Break II

    Given a string s and a dictionary of strings wordDict, add spaces in s to construct a sentence where each word is a valid dictionary word. Return all such possible sentences in any order.

    Note that the same word in the dictionary may be reused multiple times in the segmentation.

    Example 1:

    Input: s = "catsanddog", wordDict = ["cat","cats","and","sand","dog"]
    Output: ["cats and dog","cat sand dog"]
    Example 2:

    Input: s = "pineapplepenapple", wordDict = ["apple","pen","applepen","pine","pineapple"]
    Output: ["pine apple pen apple","pineapple pen apple","pine applepen apple"]
    Explanation: Note that you are allowed to reuse a dictionary word.
    Example 3:

    Input: s = "catsandog", wordDict = ["cats","dog","sand","and","cat"]
    Output: []
    """

    def wordBreak2(self, s: str, wordDict: List[str]) -> List[str]:
        word_set = set(wordDict)

        n = len(s)
        dp = [False] * (n + 1)
        table = [[] for _ in range(n + 1)]

        for i in range(1, n + 1):
            substr = s[0:i]
            if substr in word_set:
                dp[i] = True
                table[i].append(substr)

            for j in range(i):
                substr = s[j:i]
                if substr in word_set and dp[j]:
                    dp[i] = True
                    for sentence in table[j]:
                        table[i].append(sentence + " " + substr)

        return table[n]

    """
    139. Word Break

    Given a non-empty string s and a dictionary wordDict containing a list of non-empty words,
    determine if s can be segmented into a space-separated sequence of one or more dictionary words.

    dp[i] is whether the prefix s[:i] splits into words: s[:i] is a word
    itself, or some dp[j] holds and s[j:i] is a word. A set makes each word
    lookup a hash of the substring.

    LeetCode names this method wordBreak too; 140 above takes Go's name,
    wordBreak2, so the two can share a class.

    Time: O(n² · L), L the length of the substrings hashed
    Space: O(n + W), W the total characters in the dictionary
    translated from go/dsa/dp/word_break.go
    """

    def wordBreak(self, s: str, wordDict: List[str]) -> bool:
        words = set(wordDict)
        n = len(s)
        dp = [False] * (n + 1)
        for i in range(1, n + 1):
            dp[i] = s[:i] in words or any(dp[j] and s[j:i] in words for j in range(1, i))
        return dp[n]

    # wordBreakCharIndex: the same table with dp[0] = True as the base case,
    # so the whole-prefix check folds into the loop.
    # Time: O(n² · L)
    # Space: O(n + W)
    def wordBreakCharIndex(self, s: str, wordDict: List[str]) -> bool:
        words = set(wordDict)
        dp = [True] + [False] * len(s)
        for i in range(len(s)):
            dp[i + 1] = any(dp[j] and s[j:i + 1] in words for j in range(i + 1))
        return dp[len(s)]

    # wordBreakTrie: from each reachable position, walk a trie along s and
    # mark every position where a word ends, so no substring is built or
    # hashed. Go defines a Trie type; nested dicts serve here, with "$" marking
    # the end of a word (the words are lowercase letters).
    # Time: O(n² + W)
    # Space: O(n + W)
    def wordBreakTrie(self, s: str, wordDict: List[str]) -> bool:
        root: dict = {}
        for word in wordDict:
            node = root
            for ch in word:
                node = node.setdefault(ch, {})
            node["$"] = True

        dp = [True] + [False] * len(s)
        for i in range(len(s)):
            if not dp[i]:
                continue
            node = root
            for j in range(i, len(s)):
                node = node.get(s[j])
                if node is None:
                    break
                if "$" in node:
                    dp[j + 1] = True
        return dp[len(s)]

    # wordBreakNoReuse: the follow-up where each listed word can be used only
    # as many times as it appears in the list. The table above can't track
    # what is used up: for s = "abba" and ["ab", "a", "abb"], spending "a" on
    # s[:1] leaves none for "abb" + "a". So this backtracks with a Counter of
    # the words left, nesting at most len(s) calls deep.
    #
    # words = ["back", "end", "backe", "front", "start", "back", "nds", "backend"]
    # wordBreakNoReuse("backend", words)   # True
    # wordBreakNoReuse("frontend", words)  # True
    # wordBreakNoReuse("backwards", words) # False
    # wordBreakNoReuse("backback", words)  # True: "back" is listed twice
    #
    # Time: O(2ⁿ · n) worst case
    # Space: O(n + W)
    def wordBreakNoReuse(self, s: str, words: List[str]) -> bool:
        left = Counter(words)

        def backtrack(start: int) -> bool:
            if start == len(s):
                return True
            for end in range(start + 1, len(s) + 1):
                word = s[start:end]
                if left[word] > 0:
                    left[word] -= 1
                    if backtrack(end):
                        return True
                    left[word] += 1  # restore on failure
            return False

        return backtrack(0)

