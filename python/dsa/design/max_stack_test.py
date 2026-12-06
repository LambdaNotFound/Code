"""
Unit tests for max_stack.py — LeetCode 716
"""

import random

import pytest

from dsa.design.max_stack import MaxStack, MaxStackHeap

CLASSES = [MaxStack, MaxStackHeap]


@pytest.mark.parametrize("cls", CLASSES)
@pytest.mark.parametrize("ops", [
    # same cases as Test_MaxStack in go/dsa/design/max_stack_test.go:
    # ("push", x) or (method, want)
    [("push", 1), ("push", 2), ("push", 3), ("pop", 3), ("pop", 2), ("pop", 1)],
    [("push", 5), ("top", 5), ("top", 5), ("pop", 5)],
    [("push", 3), ("push", 1), ("push", 5), ("push", 2), ("peekMax", 5)],
    [("push", 1), ("push", 5), ("push", 3), ("popMax", 5), ("top", 3), ("peekMax", 3)],
    [("push", 5), ("push", 1), ("push", 5), ("popMax", 5), ("top", 1),   # duplicates:
     ("peekMax", 5), ("popMax", 5), ("top", 1)],                         # top-most first
    [("push", 5), ("push", 1), ("push", 5), ("top", 5), ("popMax", 5),   # LeetCode's example
     ("top", 1), ("peekMax", 5), ("pop", 1), ("top", 5)],
    [("push", 2), ("push", 4), ("push", 1), ("popMax", 4), ("pop", 1), ("top", 2)],
    [("push", 1), ("push", 9), ("pop", 9), ("peekMax", 1), ("top", 1)],
    [("push", -10_000_000), ("push", 10_000_000), ("push", -1), ("popMax", 10_000_000),
     ("peekMax", -1), ("pop", -1), ("peekMax", -10_000_000)],
])
def test_max_stack(cls, ops):
    s = cls()
    for i, (method, arg) in enumerate(ops):
        if method == "push":
            s.push(arg)
        else:
            assert getattr(s, method)() == arg, f"step {i}: {method}"


@pytest.mark.parametrize("cls", CLASSES)
def test_matches_model(cls):
    # as Test_MaxStack_matchesModel: a plain list, where peekMax scans for the
    # max and popMax deletes its last occurrence
    rng = random.Random(716)
    s, model = cls(), []
    for step in range(5000):
        op = rng.randrange(5)
        if not model or op == 0:
            val = rng.randrange(-10, 10)  # small range, so duplicates are common
            s.push(val)
            model.append(val)
        elif op == 1:
            assert s.pop() == model.pop(), step
        elif op == 2:
            assert s.top() == model[-1], step
        elif op == 3:
            assert s.peekMax() == max(model), step
        else:
            at = max(range(len(model)), key=lambda i: (model[i], i))
            assert s.popMax() == model.pop(at), step
