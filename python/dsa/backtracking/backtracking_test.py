"""
Unit tests for backtracking.py — LeetCode 22, 46, 47, 77, 39, 78, 90, 17 and 1593
"""

import pytest

from dsa.backtracking.backtracking import Solution


def unordered(lists: list[list[int]]) -> list[list[int]]:
    """Results come in any order; Go's tests use assert.ElementsMatch."""
    return sorted(lists)


@pytest.mark.parametrize("n, want", [
    # same cases as Test_generateParenthesis in go/dsa/backtracking/backtracking_test.go
    (3, ["((()))", "(()())", "(())()", "()(())", "()()()"]),
    (1, ["()"]),
    # Catalan number C(4)
    (4, None),
])
def test_generateParenthesis(n, want):
    got = Solution().generateParenthesis(n)
    if want is None:
        assert len(got) == 14 and len(set(got)) == 14
    else:
        assert sorted(got) == sorted(want)


PERMUTE_METHODS = ["permute", "permuteClaude", "permuteWithSliceSpread"]


@pytest.mark.parametrize("method", PERMUTE_METHODS)
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_permute and Test_permuteClaude in go/dsa/backtracking/
    ([1, 2, 3], [[1, 2, 3], [1, 3, 2], [2, 1, 3], [2, 3, 1], [3, 1, 2], [3, 2, 1]]),
    ([0, 1],    [[0, 1], [1, 0]]),
    ([1],       [[1]]),
])
def test_permute(method, nums, want):
    assert unordered(getattr(Solution(), method)(nums)) == unordered(want)


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_permuteUnique in go/dsa/backtracking/permutations_test.go
    ([1, 1, 2], [[1, 1, 2], [1, 2, 1], [2, 1, 1]]),
    ([1, 1, 1], [[1, 1, 1]]),
    ([1, 2, 3], [[1, 2, 3], [1, 3, 2], [2, 1, 3], [2, 3, 1], [3, 1, 2], [3, 2, 1]]),
    ([1],       [[1]]),
    # duplicates that are not adjacent until sorted
    ([2, 1, 2], [[1, 2, 2], [2, 1, 2], [2, 2, 1]]),
])
def test_permuteUnique(nums, want):
    original = list(nums)
    assert unordered(Solution().permuteUnique(nums)) == unordered(want)
    assert nums == original  # sorted() copies, so the caller's list is unchanged


@pytest.mark.parametrize("method", ["combine", "combineClaude"])
@pytest.mark.parametrize("n, k, want", [
    # same cases as Test_combine and Test_combineClaude in go/dsa/backtracking/
    (4, 2, [[1, 2], [1, 3], [1, 4], [2, 3], [2, 4], [3, 4]]),
    (1, 1, [[1]]),
    (3, 3, [[1, 2, 3]]),
    (5, 3, [[1, 2, 3], [1, 2, 4], [1, 2, 5], [1, 3, 4], [1, 3, 5], [1, 4, 5],
            [2, 3, 4], [2, 3, 5], [2, 4, 5], [3, 4, 5]]),
])
def test_combine(method, n, k, want):
    assert unordered(getattr(Solution(), method)(n, k)) == unordered(want)


@pytest.mark.parametrize("candidates, target, want", [
    # same cases as Test_combinationSum in go/dsa/backtracking/backtracking_test.go
    ([2, 3, 6, 7], 7, [[2, 2, 3], [7]]),
    ([2, 3, 5],    7, [[2, 2, 3], [2, 5]]),
    ([2],          1, []),
    # LeetCode example 2: one candidate used many times
    ([2, 3, 5],    8, [[2, 2, 2, 2], [2, 3, 3], [3, 5]]),
])
def test_combinationSum(candidates, target, want):
    assert unordered(Solution().combinationSum(candidates, target)) == unordered(want)


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_subsets in go/dsa/backtracking/backtracking_test.go
    ([1, 2, 3], [[1, 2, 3], [1, 2], [1, 3], [1], [2, 3], [2], [3], []]),
    ([0],       [[0], []]),
])
def test_subsets(nums, want):
    assert unordered(Solution().subsets(nums)) == unordered(want)


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_subsetsWithDup in go/dsa/backtracking/backtracking_test.go
    ([1, 2, 2], [[], [1], [1, 2], [1, 2, 2], [2], [2, 2]]),
    ([1, 2, 3], [[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]),
    ([2, 2, 2], [[], [2], [2, 2], [2, 2, 2]]),
    ([5],       [[], [5]]),
    ([3, 3],    [[], [3], [3, 3]]),
    # LeetCode example 2, and duplicates out of order
    ([0],       [[], [0]]),
    ([2, 1, 2], [[], [1], [1, 2], [1, 2, 2], [2], [2, 2]]),
])
def test_subsetsWithDup(nums, want):
    assert unordered(Solution().subsetsWithDup(nums)) == unordered(want)


@pytest.mark.parametrize("method", ["letterCombinations", "letterCombinationsBacktrack"])
@pytest.mark.parametrize("digits, want", [
    # same cases as Test_letterCombinations in go/dsa/backtracking/backtracking_test.go;
    # the order is fixed, so these compare exactly, as Go's assert.Equal does
    ("23", ["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"]),
    ("2",  ["a", "b", "c"]),
    ("",   []),
    ("7",  ["p", "q", "r", "s"]),
    ("79", [a + b for a in "pqrs" for b in "wxyz"]),  # two four-letter keys
])
def test_letterCombinations(method, digits, want):
    assert getattr(Solution(), method)(digits) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_maxUniqueSplit in go/dsa/backtracking/backtracking_test.go
    ("ababccc",          5),
    ("aba",              2),
    ("aa",               1),
    ("a",                1),
    ("abcd",             4),
    ("wwwzfvedwfvhsww",  11),
    ("abcabcabc",        6),
    ("aaaaaaaaaaaaaaaa", 5),  # lengths 1+2+3+4+6 = 16
])
def test_maxUniqueSplit(s, want):
    assert Solution().maxUniqueSplit(s) == want
