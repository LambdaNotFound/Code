"""
Unit tests for quick_sort.py — quick sort and its partitions

The 148 list sorts in quick_sort.py are tested with merge sort's, in
merge_sort_test.py.
"""

import random

import pytest

from dsa.divide_and_conquer.quick_sort import (
    partition_first,
    partition_first_desc,
    partition_last,
    partition_last_desc,
    quick_sort,
)


@pytest.mark.parametrize("arr, want", [
    # same cases as Test_quickSort in go/dsa/divide_and_conquer/quick_sort_test.go
    ([5, 6, 7, 2, 1, 0],   [0, 1, 2, 5, 6, 7]),
    ([1, 2, 3, 4, 5],      [1, 2, 3, 4, 5]),
    ([5, 4, 3, 2, 1],      [1, 2, 3, 4, 5]),
    ([],                   []),
    ([42],                 [42]),
    ([3, 1],               [1, 3]),
    ([3, 1, 2, 1, 3],      [1, 1, 2, 3, 3]),
    ([7, 7, 7, 7],         [7, 7, 7, 7]),
    ([-3, -1, -7, 2, 0],   [-7, -3, -1, 0, 2]),
])
def test_quick_sort(arr, want):
    arr = arr[:]
    quick_sort(arr, 0, len(arr) - 1)
    assert arr == want


def test_quick_sort_matches_sorting():
    rng = random.Random(16)
    for _ in range(200):
        arr = [rng.randint(-5, 5) for _ in range(rng.randint(0, 40))]
        want = sorted(arr)
        quick_sort(arr, 0, len(arr) - 1)
        assert arr == want


def test_quick_sort_sorted_input_passes_the_recursion_limit():
    # sorted input splits off one element per pass: 1,500 passes, which
    # recursion would nest past Python's limit of 1,000
    arr = list(range(1_500))
    quick_sort(arr, 0, len(arr) - 1)
    assert arr == list(range(1_500))


@pytest.mark.parametrize("partition, arr, low, high, want_index, want_arr", [
    # same cases as Test_partitionLast, Test_partitionLastDesc,
    # Test_partitionFirst and Test_partitionFirstDesc in
    # go/dsa/divide_and_conquer/quick_sort_test.go
    (partition_last,       [7, 3, 4, 6, 5, 5], 0, 5, 2, [3, 4, 5, 6, 5, 7]),
    (partition_last,       [3, 7, 5, 9, 3],    0, 4, 0, [3, 7, 5, 9, 3]),  # nothing < 3
    (partition_last,       [5, 2],             0, 1, 0, [2, 5]),
    (partition_last,       [0, 5, 3, 1, 0],    1, 4, 1, [0, 0, 3, 1, 5]),  # a subrange
    (partition_last_desc,  [7, 3, 4, 6, 5, 5], 0, 5, 2, [7, 6, 5, 3, 5, 4]),
    (partition_last_desc,  [2, 5],             0, 1, 0, [5, 2]),
    (partition_last_desc,  [3, 1, 2, 9],       0, 3, 0, [9, 1, 2, 3]),     # pivot already largest
    (partition_first,      [7, 3, 4, 6, 5, 5], 0, 5, 5, [5, 3, 4, 6, 5, 7]),
    (partition_first,      [1, 4, 3, 2],       0, 3, 0, [1, 4, 3, 2]),     # pivot smallest
    (partition_first,      [3, 1],             0, 1, 1, [1, 3]),
    (partition_first,      [5, 1, 2, 3, 4],    0, 4, 4, [4, 1, 2, 3, 5]),  # all smaller
    (partition_first_desc, [7, 3, 4, 6, 5, 5], 0, 5, 0, [7, 3, 4, 6, 5, 5]),
    (partition_first_desc, [1, 4, 3, 2],       0, 3, 3, [2, 4, 3, 1]),     # pivot smallest
    (partition_first_desc, [1, 3],             0, 1, 1, [3, 1]),
    (partition_first_desc, [5, 4, 3, 2, 1],    0, 4, 0, [5, 4, 3, 2, 1]),  # pivot largest
])
def test_partition(partition, arr, low, high, want_index, want_arr):
    arr = arr[:]
    assert partition(arr, low, high) == want_index
    assert arr == want_arr


@pytest.mark.parametrize("partition, pivot_at, goes_before", [
    # which end the pivot comes from, and what holds for every value before it
    (partition_last,       lambda low, high: high, lambda v, p: v < p),
    (partition_last_desc,  lambda low, high: high, lambda v, p: v > p),
    (partition_first,      lambda low, high: low,  lambda v, p: v <= p),
    (partition_first_desc, lambda low, high: low,  lambda v, p: v > p),
])
def test_partition_on_random_ranges(partition, pivot_at, goes_before):
    rng = random.Random(24)
    for _ in range(300):
        before = [rng.randint(0, 6) for _ in range(rng.randint(1, 20))]
        low = rng.randrange(len(before))
        high = rng.randint(low, len(before) - 1)
        pivot = before[pivot_at(low, high)]

        arr = before[:]
        got = partition(arr, low, high)

        assert arr[got] == pivot
        for i in range(low, high + 1):
            if i != got:
                assert (i < got) == goes_before(arr[i], pivot), (arr, got)
        assert arr[:low] == before[:low] and arr[high + 1:] == before[high + 1:]
