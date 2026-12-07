"""
Unit tests for heap.py — LeetCode 3408
"""

import random

from dsa.heap.heap import TaskManager


def test_task_manager():
    # same calls as Test_TaskManager in go/dsa/heap/heap_test.go: LeetCode's example
    tm = TaskManager([[1, 101, 10], [2, 102, 20], [3, 103, 15]])
    tm.add(4, 104, 5)
    tm.edit(102, 8)
    assert tm.execTop() == 3  # 103 at 15 now leads
    tm.rmv(101)
    tm.add(5, 105, 15)
    assert tm.execTop() == 5
    assert tm.execTop() == 2
    assert tm.execTop() == 4
    assert tm.execTop() == -1

    # a task edited away from a priority and back runs once
    back = TaskManager([[7, 1, 5]])
    back.edit(1, 9)
    back.edit(1, 5)
    assert back.execTop() == 7
    assert back.execTop() == -1


def test_task_manager_matches_model():
    # a plain dict is the model: execTop scans it for the best (priority, taskId)
    rng = random.Random(3408)
    for _ in range(100):
        model: dict[int, tuple[int, int]] = {}
        tm = TaskManager([])
        for _ in range(60):
            task = rng.randrange(8)  # small ids, so removed tasks come back
            op = rng.randrange(4)
            if op == 0 and task not in model:
                user, priority = rng.randrange(5), rng.randrange(4)
                model[task] = (user, priority)
                tm.add(user, task, priority)
            elif op == 1 and task in model:
                priority = rng.randrange(4)
                model[task] = (model[task][0], priority)
                tm.edit(task, priority)
            elif op == 2 and task in model:
                del model[task]
                tm.rmv(task)
            elif op == 3:
                want = -1
                if model:
                    best = max(model, key=lambda t: (model[t][1], t))
                    want = model.pop(best)[0]
                assert tm.execTop() == want
