"""
Unit tests for nested_integer.py — LeetCode 339 and 341
"""

import pytest

from dsa.dfs.nested_integer import NestedInteger, NestedIterator, NestedIteratorStack, Solution


def nested(value) -> list[NestedInteger]:
    """Builds LeetCode's input from Python lists: [[1,1],2] reads as it prints."""

    def wrap(v):
        return NestedInteger(v if isinstance(v, int) else [wrap(x) for x in v])

    return [wrap(v) for v in value]


@pytest.mark.parametrize("method", ["depthSum", "depthSumDFS"])
@pytest.mark.parametrize("value, want", [
    # same cases as Test_depthSum in go/dsa/dfs/nested_integer_test.go
    ([[1, 1], 2, [1, 1]], 10),  # LeetCode 1
    ([1, [4, [6]]], 27),        # LeetCode 2
    ([0], 0),                   # LeetCode 3
    ([5], 5),
    ([[[3]]], 9),
    ([-1, [-2]], -5),
    ([[], [[]], 3], 3),

    ([[[[[[[[[[1]]]]]]]]]], 10),  # depth 10
])
def test_depthSum(method, value, want):
    assert getattr(Solution(), method)(nested(value)) == want


ITERATORS = [NestedIterator, NestedIteratorStack]


def drain(it) -> list[int]:
    out = []
    while it.hasNext():
        out.append(it.next())
    return out


@pytest.mark.parametrize("cls", ITERATORS)
@pytest.mark.parametrize("value, want", [
    # same cases as Test_NestedIterator in go/dsa/dfs/nested_integer_test.go
    ([[1, 1], 2, [1, 1]], [1, 1, 2, 1, 1]),  # LeetCode 1
    ([1, [4, [6]]], [1, 4, 6]),              # LeetCode 2
    ([7], [7]),
    ([[1, 2], [3, 4]], [1, 2, 3, 4]),
    ([[[1, 2]]], [1, 2]),
    ([], []),
    ([[], 3], [3]),
    ([[[]], []], []),
    ([1, [], [[], 2], [[]]], [1, 2]),

    ([0, [0]], [0, 0]),  # 0 is a value, not a missing one
])
def test_NestedIterator(cls, value, want):
    assert drain(cls(nested(value))) == want


@pytest.mark.parametrize("cls", ITERATORS)
def test_hasNext_is_idempotent(cls):
    # as Test_NestedIterator_HasNext_idempotent
    it = cls(nested([1, [], 2]))
    assert it.hasNext() and it.hasNext()
    assert it.next() == 1
    assert it.hasNext()
    assert it.next() == 2
    assert not it.hasNext() and not it.hasNext()


def test_stack_next_without_hasNext():
    # as Test_NestedIteratorStack_NextWithoutHasNext
    it = NestedIteratorStack(nested([[], [[1]], 2]))
    assert it.next() == 1
    assert it.next() == 2
    assert not it.hasNext()
