"""
Unit tests for min_stack.py — LeetCode 155
"""

import random

from dsa.design.min_stack import MinStack


def test_leetcode_example():
    # same case as Test_MinStack/leetcode_example in go/dsa/design/min_stack_test.go
    stack = MinStack()
    stack.push(-2)
    stack.push(0)
    stack.push(-3)
    assert stack.getMin() == -3
    stack.pop()
    assert stack.top() == 0
    assert stack.getMin() == -2


def test_duplicate_minimum_survives_one_pop():
    # with < instead of <=, the second 0 would not reach mins, and popping it
    # would drop the only 0 there
    stack = MinStack()
    for val in (0, 1, 0):
        stack.push(val)
    stack.pop()
    assert stack.getMin() == 0
    stack.pop()
    assert stack.getMin() == 0


def test_ascending_pushes_keep_first_minimum():
    stack = MinStack()
    for val in (1, 2, 3):
        stack.push(val)
    assert stack.getMin() == 1
    stack.pop()
    stack.pop()
    assert stack.getMin() == 1
    assert stack.top() == 1


def test_descending_pushes_restore_minimum_on_pop():
    stack = MinStack()
    for val in (3, 2, 1):
        stack.push(val)
    assert stack.getMin() == 1
    stack.pop()
    assert stack.getMin() == 2
    stack.pop()
    assert stack.getMin() == 3


def test_int32_limits():
    stack = MinStack()
    stack.push(2**31 - 1)
    stack.push(-(2**31))
    assert stack.getMin() == -(2**31)
    stack.pop()
    assert stack.getMin() == 2**31 - 1


def test_matches_scan():
    # as Test_MinStack_matchesScan: getMin against min() of a plain list
    rng = random.Random(155)
    stack, model = MinStack(), []
    for step in range(2000):
        if not model or rng.randrange(2) == 0:
            val = rng.randrange(-5, 5)
            stack.push(val)
            model.append(val)
        else:
            stack.pop()
            model.pop()
        if model:
            assert stack.top() == model[-1], f"step {step}"
            assert stack.getMin() == min(model), f"step {step}"
