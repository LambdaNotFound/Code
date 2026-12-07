"""
Unit tests for merge_sort.py — LeetCode 148
"""

import random

import pytest

from dsa.linked_list.merge_sort import Solution
from dsa.utils import build_list, list_to_vals

METHODS = ["sortList", "sortListBottomUp"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("vals, want", [
    # same cases as Test_sortList in go/dsa/linked_list/merge_sort_test.go
    ([4, 2, 1, 3], [1, 2, 3, 4]),
    ([5, 4, 3, 2, 1], [1, 2, 3, 4, 5]),
    ([1, 2, 3, 4, 5], [1, 2, 3, 4, 5]),
    ([3, 1, 2, 1, 3], [1, 1, 2, 3, 3]),
    ([1], [1]),
    ([1, 2], [1, 2]),
    ([2, 1], [1, 2]),
    ([2, 2, 2], [2, 2, 2]),
    ([], []),
])
def test_sort_list(method, vals, want):
    assert list_to_vals(getattr(Solution(), method)(build_list(vals))) == want


@pytest.mark.parametrize("method", METHODS)
def test_sort_list_matches_sorted(method):
    rng = random.Random(148)
    for _ in range(300):
        vals = [rng.randint(0, 9) for _ in range(rng.randint(0, 20))]
        assert list_to_vals(getattr(Solution(), method)(build_list(vals))) == sorted(vals), vals
    vals = [100_000 - 4 * i for i in range(50_000)]  # LeetCode's 5 × 10⁴ nodes, falling
    assert list_to_vals(getattr(Solution(), method)(build_list(vals))) == sorted(vals)
