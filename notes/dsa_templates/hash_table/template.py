"""Hash maps and sets: complement lookup, grouping by a canonical key, run
detection with a set, and counting.

Lines marked SLOT change from problem to problem. dict keeps insertion
order (3.7+), so groups come out in first-seen order for free.
"""

from collections import Counter, defaultdict


def two_sum(nums: list[int], target: int) -> tuple[int, int] | None:
    """Indices i < j with nums[i] + nums[j] == target, one pass. 1, 219.

    >>> two_sum([2, 7, 11, 15], 9), two_sum([3, 3], 6), two_sum([3], 6)
    ((0, 1), (0, 1), None)
    """
    seen: dict[int, int] = {}  # value -> index
    for j, v in enumerate(nums):
        if target - v in seen:  # SLOT: what partner to look up
            return seen[target - v], j
        seen[v] = j  # after the lookup, so v never pairs with itself
    return None


def group_anagrams(words: list[str]) -> list[list[str]]:
    """Group anagrams by a canonical key, in first-seen order. 49, 249.

    >>> group_anagrams(["eat", "tea", "tan", "ate", "nat", "bat"])
    [['eat', 'tea', 'ate'], ['tan', 'nat'], ['bat']]
    """
    groups: defaultdict[tuple[int, ...], list[str]] = defaultdict(list)
    for w in words:
        key = [0] * 26  # SLOT: the canonical form; "".join(sorted(w)) also works
        for ch in w:
            key[ord(ch) - ord("a")] += 1
        groups[tuple(key)].append(w)  # lists aren't hashable; tuples are
    return list(groups.values())


def longest_consecutive(nums: list[int]) -> int:
    """Longest run of consecutive integers in O(n). 128.

    >>> longest_consecutive([100, 4, 200, 1, 3, 2]), longest_consecutive([])
    (4, 0)
    """
    values = set(nums)
    best = 0
    for v in values:
        if v - 1 in values:
            continue  # not the start of a run
        n = 1
        while v + n in values:
            n += 1
        best = max(best, n)
    return best


def can_construct(ransom: str, magazine: str) -> bool:
    """Can ransom be built from magazine's letters? 383, 242, 387.

    Counter subtraction drops non-positive counts, so it's empty exactly
    when the magazine covers every letter.

    >>> can_construct("aa", "aab"), can_construct("aa", "ab")
    (True, False)
    """
    return not Counter(ransom) - Counter(magazine)  # SLOT: the balance check
