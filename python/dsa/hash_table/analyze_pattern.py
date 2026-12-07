"""
LeetCode hash table problems: analyze user website visit pattern

translated from go/dsa/hash_table/analyze_pattern.go
"""

from collections import Counter, defaultdict
from itertools import combinations


class Solution:
    """
    1152. Analyze User Website Visit Pattern

    Each visit is username[i], timestamp[i] and website[i]. A pattern is three
    websites in order, and its score is the number of users who visited them
    in that order, not necessarily one right after another. Return the pattern
    with the highest score, the lexicographically smallest on a tie.

    Sort the visits by time and group them by user, then count every ordered
    triple of a user's websites once per user: combinations yields the triples
    in order, and a set of them makes a user who repeats a pattern add only 1.
    Every pattern with the top score is collected, and the smallest wins.

    Time: O(n log n + U × L³), U users with at most L visits each
    Space: O(P), P the distinct patterns
    translated from go/dsa/hash_table/analyze_pattern.go
    """

    def mostVisitedPattern(self, username: list[str], timestamp: list[int], website: list[str]) -> list[str]:
        sites_by_user = defaultdict(list)
        for _, user, site in sorted(zip(timestamp, username, website)):
            sites_by_user[user].append(site)

        score = Counter()
        for sites in sites_by_user.values():
            score.update(set(combinations(sites, 3)))

        top = max(score.values())
        return list(min(pattern for pattern, count in score.items() if count == top))

    # mostVisitedPatternClaude: the same once-per-user count, with the best
    # pattern found in one pass: the smallest key (-score, pattern) is the
    # highest score, and on a tie the lexicographically smallest pattern.
    # Time: O(n log n + U × L³)
    # Space: O(P)
    def mostVisitedPatternClaude(self, username: list[str], timestamp: list[int], website: list[str]) -> list[str]:
        sites_by_user = defaultdict(list)
        for _, user, site in sorted(zip(timestamp, username, website)):
            sites_by_user[user].append(site)

        score = Counter(pattern for sites in sites_by_user.values() for pattern in set(combinations(sites, 3)))
        return list(min(score, key=lambda pattern: (-score[pattern], pattern)))
