"""
Unit tests for queue_using_stacks.py — LeetCode 232
"""

from collections import deque
import random

from dsa.design.queue_using_stacks import MyQueue

# same cases as Test_MyQueue in go/dsa/design/queue_using_stacks_test.go


def test_empty_on_construction():
    assert MyQueue().empty()


def test_not_empty_after_push():
    q = MyQueue()
    q.push(1)
    assert not q.empty()


def test_fifo_order_pop():
    q = MyQueue()
    for x in (1, 2, 3):
        q.push(x)
    assert [q.pop(), q.pop(), q.pop()] == [1, 2, 3]


def test_peek_does_not_remove():
    q = MyQueue()
    q.push(10)
    q.push(20)
    assert q.peek() == 10
    assert q.peek() == 10
    assert q.pop() == 10


def test_empty_after_all_popped():
    q = MyQueue()
    q.push(1)
    q.pop()
    assert q.empty()


def test_interleaved_push_pop():
    q = MyQueue()
    q.push(1)
    q.push(2)
    assert q.pop() == 1
    q.push(3)
    assert q.pop() == 2
    assert q.pop() == 3
    assert q.empty()


def test_leetcode_example():
    q = MyQueue()
    q.push(1)
    q.push(2)
    assert q.peek() == 1
    assert q.pop() == 1
    assert not q.empty()


def test_matches_deque():
    rng = random.Random(232)
    q, model = MyQueue(), deque()
    for step in range(2000):
        op = rng.randrange(3)
        if not model or op == 0:
            q.push(step)
            model.append(step)
        elif op == 1:
            assert q.pop() == model.popleft(), f"step {step}"
        else:
            assert q.peek() == model[0], f"step {step}"
        assert q.empty() == (not model)
