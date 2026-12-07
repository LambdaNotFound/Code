"""
Unit tests for course_schedule_iii.py — LeetCode 630
"""

import itertools
import random

import pytest

from dsa.greedy.course_schedule_iii import Solution


@pytest.mark.parametrize("courses, want", [
    # same cases as Test_scheduleCourse in go/dsa/greedy/course_schedule_iii_test.go
    ([[100, 200], [200, 1300], [1000, 1250], [2000, 3200]], 3),
    ([[1, 2], [2, 3], [3, 4]],                              2),
    ([[3, 2], [4, 3]],                                      0),
    ([[5, 5], [4, 6], [2, 6]],                              2),
    ([[3, 2], [4, 3], [2, 4], [1, 100]],                    2),
    ([],                                                    0),
    ([[5, 10]],                                             1),
    ([[10, 5]],                                             0),
    ([[1, 5], [2, 5], [3, 5], [4, 5]],                      2),  # the two shortest
    ([[2, 2], [3, 4], [10, 100]],                           2),
])
def test_schedule_course(courses, want):
    assert Solution().scheduleCourse(courses) == want


def most_courses(courses: list[list[int]]) -> int:
    """Try every set: one can be taken exactly when taking it in deadline order meets every deadline."""
    best = 0
    for size in range(1, len(courses) + 1):
        for chosen in itertools.combinations(sorted(courses, key=lambda c: c[1]), size):
            ends = itertools.accumulate(duration for duration, _ in chosen)
            if all(end <= last for end, (_, last) in zip(ends, chosen)):
                best = size
                break
    return best


def test_schedule_course_matches_brute_force():
    rng = random.Random(630)
    for _ in range(300):
        courses = [[rng.randint(1, 6), rng.randint(1, 15)] for _ in range(rng.randint(1, 9))]
        assert Solution().scheduleCourse(courses) == most_courses(courses), courses


def test_schedule_course_largest_input():
    # LeetCode's 10⁴ courses: course i takes 1 day and is due on day i+1, so
    # all fit; doubling every duration halves what fits
    n = 10_000
    assert Solution().scheduleCourse([[1, i + 1] for i in range(n)]) == n
    assert Solution().scheduleCourse([[2, i + 1] for i in range(n)]) == n // 2
