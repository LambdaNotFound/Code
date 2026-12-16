"""
Unit tests for next_beautiful_number.py — Next Greater Numerically Balanced Number (LeetCode 2048)
"""

import random
from bisect import bisect_right
from itertools import combinations, permutations

import pytest

from dsa.backtracking.next_beautiful_number import Solution

METHODS = ["nextBeautifulNumber", "nextBeautifulNumberNaive"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("n, want", [
    # LeetCode examples
    (1,    22),    # next balanced > 1 is 22 (two 2s); 1 itself is balanced but not strictly greater
    (1000, 1333),

    # Just below a balanced number
    (1332, 1333),

    # Exact balanced number — must return strictly next
    (1333, 3133),  # 2222 is invalid (digit 2 appears 4 times, not 2); next is 3133

    # Boundary at the start
    (0,    1),

    # n=3000: 3111 is invalid (digit 1 appears 3 times, not 1); next is 3133
    (3000, 3133),

    # Last 4-digit balanced number; 4444 (digit 4 appears 4 times) is next
    (3333, 4444),

    # 13333 is invalid (digit 3 appears 4 times, not 3); next is 14444
    (13000, 14444),

    # After the last permutation of 1333
    (3331, 4444),

    # 666666 is the largest 6-digit balanced number: the widest gap
    (666665, 666666),
    (666666, 1224444),

    # Largest n
    (10**6, 1224444),
])
def test_next_beautiful_number(method, n, want):
    assert getattr(Solution(), method)(n) == want


def _balanced_numbers() -> list[int]:
    """Every balanced number of up to 7 digits, built a different way from the
    solution: pick digits whose sum fits in 7, then take every permutation of
    each digit d written d times."""
    found = set()
    for r in range(1, 8):
        for digits in combinations(range(1, 8), r):
            if sum(digits) <= 7:
                multiset = "".join(str(d) * d for d in digits)
                found.update(int("".join(p)) for p in permutations(multiset))
    return sorted(found)


BALANCED = _balanced_numbers()
IN_RANGE = [b for b in BALANCED if b <= 10**6]


def test_balanced_count():
    assert len(BALANCED) == 278
    assert BALANCED[:4] == [1, 22, 122, 212]
    assert len(IN_RANGE) == 109


@pytest.mark.parametrize("n", [b - 1 for b in IN_RANGE] + IN_RANGE + random.Random(2048).sample(range(10**6 + 1), 50))
def test_nextBeautifulNumber_matches_permutations(n):
    assert Solution().nextBeautifulNumber(n) == BALANCED[bisect_right(BALANCED, n)]


# The naive version is slow where the gaps are wide, so it gets n just below
# every balanced number and n at those up to 10^5.
@pytest.mark.parametrize("n", [b - 1 for b in IN_RANGE] + [b for b in IN_RANGE if b <= 10**5])
def test_nextBeautifulNumberNaive_matches_permutations(n):
    assert Solution().nextBeautifulNumberNaive(n) == BALANCED[bisect_right(BALANCED, n)]
