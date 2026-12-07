"""
Unit tests for task_scheduler.py — LeetCode 621
"""

import random
from collections import Counter
from functools import cache

import pytest

from dsa.heap.task_scheduler import Solution

METHODS = ["leastInterval", "leastIntervalClaude"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("tasks, n, want", [
    # same cases as Test_leastInterval in go/dsa/heap/task_scheduler_test.go
    ("AAABBB",       2, 8),
    ("AAABBB",       0, 6),
    ("AAAAAABCDEFG", 2, 16),
    ("A",            5, 1),
    ("ABC",          2, 3),
    ("AAA",          2, 7),
    ("AAA",          0, 3),
    ("AABB",         2, 5),
])
def test_least_interval(method, tasks, n, want):
    assert getattr(Solution(), method)(list(tasks), n) == want


def fewest_intervals(tasks: str, n: int) -> int:
    """Search every choice at every interval; copied from python/dsa/greedy/greedy_test.py."""
    labels = sorted(Counter(tasks))

    @cache
    def search(left: tuple[int, ...], wait: tuple[int, ...]) -> int:
        if not any(left):
            return 0
        ticked = tuple(max(0, w - 1) for w in wait)
        options = []
        if any(wait):  # idling with nothing cooling down would return to this state
            options.append(search(left, ticked))
        for i in range(len(labels)):
            if left[i] and not wait[i]:
                options.append(search(left[:i] + (left[i] - 1,) + left[i + 1:], ticked[:i] + (n,) + ticked[i + 1:]))
        return 1 + min(options)

    counts = Counter(tasks)
    return search(tuple(counts[label] for label in labels), (0,) * len(labels))


@pytest.mark.parametrize("method", METHODS)
def test_least_interval_matches_search(method):
    rng = random.Random(621)
    for _ in range(200):
        tasks = "".join(rng.choice("ABC") for _ in range(rng.randint(1, 7)))
        n = rng.randint(0, 3)
        assert getattr(Solution(), method)(list(tasks), n) == fewest_intervals(tasks, n), (tasks, n)


def test_least_interval_largest_inputs():
    # LeetCode's 10⁴ tasks: one kind with cooldown 100, then every letter evenly
    assert Solution().leastIntervalClaude(["A"] * 10_000, 100) == 10_000 + 9_999 * 100
    mixed = list("ABCDEFGHIJKLMNOPQRSTUVWXYZ" * 384)
    assert Solution().leastIntervalClaude(mixed, 25) == len(mixed)
    assert Solution().leastInterval(["A"] * 1_000, 100) == 1_000 + 999 * 100  # the interval-by-interval version, smaller
