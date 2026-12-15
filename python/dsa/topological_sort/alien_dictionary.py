"""
LeetCode 269. Alien Dictionary, by Kahn's algorithm and by DFS

translated from go/dsa/topological_sort/alien_dictionary.go
"""

from collections import defaultdict, deque


class Solution:
    """
    269. Alien Dictionary

    An alien language uses the English letters in an unknown order, and
    words is sorted lexicographically by its rules. Return its letters in
    that order (any one, if several fit), or "" if no order fits.

    A string a is lexicographically smaller than a string b if either of the following is true:
        a). The first letter where they differ is smaller in a than in b.
        b). a is a prefix of b and a.length < b.length.

    invalid lex order: words=["aaa", "aa", "a"]

    Each pair of adjacent words gives at most one rule: at their first
    differing letter, the first word's letter comes first. A longer word
    before its own prefix fits no order. Then Kahn's algorithm over the
    letters, appending each letter as it leaves the queue.

    Time:
    Step 1 - collect chars:     O(C)    iterate every character in every word
    Step 2 - extract rules:     O(C)    compare adjacent words, total chars compared ≤ C
    Step 3 - compute indegree:  O(U)    U = unique chars ≤ 26, edges ≤ U²
    Step 4 - Kahn's BFS:        O(V+E)  V = unique chars ≤ 26, E = edges ≤ U²
    ─────────────────────────────────────────────────────
    total:                      O(C)    dominated by word scanning

    Space:
    char_set:   O(U) ≤ O(26)
    adj_list:   O(U + E) ≤ O(26 + 26²)
    indegree:   O(U) ≤ O(26)
    queue:      O(U) ≤ O(26)
    result:     O(U) ≤ O(26)


          Complexity    Bottleneck
    Time  O(C)          scanning input words
    Space O(1)          bounded by alphabet size 26
    translated from go/dsa/topological_sort/alien_dictionary.go
    """

    def alienOrder(self, words: list[str]) -> str:
        # Step 1: collect all unique characters
        char_set = {ch for word in words for ch in word}

        # Step 2: extract ordering rules by comparing adjacent words
        adj_list: defaultdict[str, list[str]] = defaultdict(list)
        for w1, w2 in zip(words, words[1:]):
            for a, b in zip(w1, w2):
                if a != b:
                    adj_list[a].append(b)
                    break
            else:
                if len(w1) > len(w2):  # w2 is a prefix of w1: invalid
                    return ""

        # Step 3: compute indegree for each character
        indegree = {ch: 0 for ch in char_set}
        for neighbors in adj_list.values():
            for neighbor in neighbors:
                indegree[neighbor] += 1

        # Step 4: topological sort via Kahn's algorithm,
        # seeded with every zero-indegree character
        queue = deque(ch for ch in char_set if indegree[ch] == 0)
        result: list[str] = []
        while queue:
            ch = queue.popleft()
            result.append(ch)
            for neighbor in adj_list[ch]:
                indegree[neighbor] -= 1
                if indegree[neighbor] == 0:
                    queue.append(neighbor)

        if len(result) != len(char_set):
            return ""
        return "".join(result)

    # alienOrderDFS takes the same rules and sorts the letters by DFS
    # instead. A letter is appended only after every letter it must precede
    # (post-order), so the reversed result is an order. Reaching a letter
    # that is still on the DFS path means a cycle. The DFS is at most 26
    # calls deep.
    #
    # Time: O(C), as above: the DFS is O(V+E) with V ≤ 26, E ≤ 26²
    # Space: O(1), bounded by the alphabet
    def alienOrderDFS(self, words: list[str]) -> str:
        # Step 1: collect all unique characters
        char_set = {ch for word in words for ch in word}

        # Step 2: extract ordering rules by comparing adjacent words
        adj_list: defaultdict[str, list[str]] = defaultdict(list)
        for w1, w2 in zip(words, words[1:]):
            for a, b in zip(w1, w2):
                if a != b:
                    adj_list[a].append(b)
                    break
            else:
                # invalid: "apple" before "app" is impossible
                if len(w1) > len(w2):
                    return ""

        # Step 3: DFS topological sort
        # three states:
        # 0 = unvisited
        # 1 = visiting (currently in DFS stack — cycle detection)
        # 2 = visited  (fully processed)
        state = dict.fromkeys(char_set, 0)
        result: list[str] = []

        def dfs(ch: str) -> bool:
            if state[ch] == 1:
                return False  # currently in stack = cycle detected
            if state[ch] == 2:
                return True  # already fully processed — skip
            state[ch] = 1  # mark as visiting
            for neighbor in adj_list[ch]:
                if not dfs(neighbor):
                    return False
            state[ch] = 2  # mark as fully visited — post order
            result.append(ch)  # append AFTER all dependencies explored
            return True

        for ch in char_set:
            if not dfs(ch):
                return ""

        # reverse post-order to get topological order
        return "".join(reversed(result))
