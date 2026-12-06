"""
Unit tests for linked_hashmap.py — LeetCode 1429
"""

from concurrent.futures import ThreadPoolExecutor

import pytest

from dsa.design.linked_hashmap import FirstUnique


def add(value):
    return ("add", value)


def show(want):
    return ("show", want)


@pytest.mark.parametrize("init, ops", [
    # same cases as Test_FirstUnique in go/dsa/design/linked_hashmap_test.go
    ([2, 3, 5], [show(2), add(5), show(2), add(2), show(3), add(3), show(-1)]),  # LeetCode 1
    ([7] * 10, [show(-1), add(7), show(-1), add(3), show(3)]),                     # LeetCode 2
    ([2, 3, 5], [show(2), add(5), add(2), add(3), show(-1), add(4), show(4)]),
    ([], [show(-1)]),
    ([42], [show(42)]),
    ([42], [show(42), add(42), show(-1)]),
    ([1, 1, 2, 2, 3, 3], [show(-1)]),
    ([1, 2, 3], [show(1), add(1), show(2), add(2), show(3), add(3), show(-1)]),
    ([5, 3, 8], [show(5), add(10), show(5), add(5), show(3), add(3), show(8),
                 add(8), show(10)]),                                   # a new unique joins the back
    ([1], [add(1)] * 100 + [show(-1)]),
    ([1, 2, 3], [add(1)] * 50 + [show(2)]),
    ([3, 1, 2], [show(3)] * 10),
    ([1, 1], [show(-1), add(5), show(5)]),
    ([1, 1, 2, 2], [show(-1), add(3), show(3), add(4), show(3), add(3), show(4)]),
    ([10, 20, 30], [show(10), add(30), show(10), add(10), show(20), add(40), show(20),
                    add(20), show(40), add(40), show(-1)]),
])
def test_first_unique(init, ops):
    fu = FirstUnique(init)
    for i, (op, val) in enumerate(ops):
        if op == "add":
            fu.add(val)
        else:
            assert fu.showFirstUnique() == val, f"step {i}"
    # uniques holds exactly the values that are still unique
    assert set(fu.uniques) == {v for v, count in fu.freq.items() if count == 1}


# same scenarios as Test_FirstUnique_Concurrent


def test_concurrent_adds_distinct_values():
    fu = FirstUnique([])
    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(fu.add, range(1, 51)))
    assert fu.showFirstUnique() != -1
    assert set(fu.uniques) == set(range(1, 51))


def test_concurrent_reads_only():
    fu = FirstUnique([7, 3, 5])
    with ThreadPoolExecutor(max_workers=8) as pool:
        results = list(pool.map(lambda _: fu.showFirstUnique(), range(50)))
    assert results == [7] * 50


def test_concurrent_mixed_reads_and_writes():
    fu = FirstUnique([])
    with ThreadPoolExecutor(max_workers=8) as pool:
        adds = [pool.submit(fu.add, v) for v in range(1, 51)]
        reads = [pool.submit(fu.showFirstUnique) for _ in range(50)]
        for f in adds:
            f.result()
        assert all(f.result() == -1 or 1 <= f.result() <= 50 for f in reads)
    assert set(fu.uniques) == set(range(1, 51))


def test_concurrent_same_value_becomes_duplicate():
    fu = FirstUnique([1, 2])
    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(lambda _: fu.add(1), range(50)))
    assert fu.showFirstUnique() == 2
    assert fu.freq[1] == 51
