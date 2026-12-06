"""
Unit tests for maximum_frequency_stack.py — LeetCode 895
"""

from collections import Counter
import random

import pytest

from dsa.design.maximum_frequency_stack import FreqStack


@pytest.mark.parametrize("pushes, pops", [
    # same cases as Test_FreqStack in go/dsa/design/maximum_frequency_stack_test.go
    ([5, 7, 5, 7, 4, 5], [5, 7, 5, 4]),  # LeetCode's example
    ([42],               [42]),
    ([1, 1, 1],          [1, 1, 1]),
    ([1, 2],             [2, 1]),        # tie broken by recency

    ([1, 2, 1, 2, 3],    [2, 1, 3, 2, 1]),
    ([10**9, 0, 10**9],  [10**9, 0, 10**9]),
])
def test_push_then_pop(pushes, pops):
    fs = FreqStack()
    for val in pushes:
        fs.push(val)
    assert [fs.pop() for _ in pops] == pops


def test_push_after_pop_restores_frequency():
    fs = FreqStack()
    fs.push(1)
    fs.push(1)
    fs.pop()
    fs.push(2)
    fs.push(2)
    assert fs.pop() == 2
    assert fs.pop() == 2  # tie at freq=1, 2 pushed more recently


def test_matches_model():
    # a plain list: pop the most frequent value, the one nearest the top on ties
    rng = random.Random(895)
    fs, model = FreqStack(), []
    for step in range(3000):
        if not model or rng.randrange(3):
            val = rng.randrange(6)
            fs.push(val)
            model.append(val)
        else:
            counts = Counter(model)
            top = max(counts.values())
            at = max(i for i, v in enumerate(model) if counts[v] == top)
            assert fs.pop() == model.pop(at), step
