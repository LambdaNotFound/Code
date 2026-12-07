"""
Unit tests for smallest_unoccupied_chair.py — LeetCode 1942
"""

import copy
import random

import pytest

from dsa.heap.smallest_unoccupied_chair import Solution


@pytest.mark.parametrize("times, target, want", [
    # same cases as Test_smallestChair in go/dsa/heap/smallest_unoccupied_chair_test.go
    ([[1, 4], [2, 3], [4, 6]],          1, 1),
    ([[3, 10], [1, 5], [2, 6]],         0, 2),
    ([[1, 5]],                          0, 0),
    ([[1, 2], [3, 4], [5, 6]],          2, 0),
    ([[5, 10], [1, 20]],                0, 1),
    ([[1, 5], [2, 6], [3, 7], [10, 15]], 3, 0),
])
def test_smallest_chair(times, target, want):
    assert Solution().smallestChair(times, target) == want


def chair_by_simulation(times: list[list[int]], target: int) -> int:
    """Step through time: people leave first, then each arrival takes the smallest empty chair."""
    chairs: list[int | None] = []
    for moment in range(max(leave for _, leave in times) + 1):
        chairs = [None if friend is not None and times[friend][1] == moment else friend for friend in chairs]
        for friend, (arrive, _) in enumerate(times):
            if arrive == moment:
                chair = chairs.index(None) if None in chairs else len(chairs)
                if chair == len(chairs):
                    chairs.append(None)
                chairs[chair] = friend
                if friend == target:
                    return chair
    return -1


def test_smallest_chair_matches_simulation():
    rng = random.Random(1942)
    for _ in range(300):
        n = rng.randint(2, 9)
        times = [[a, a + rng.randint(1, 8)] for a in rng.sample(range(20), n)]  # distinct arrivals
        target = rng.randrange(n)
        assert Solution().smallestChair(copy.deepcopy(times), target) == chair_by_simulation(times, target), (times, target)
