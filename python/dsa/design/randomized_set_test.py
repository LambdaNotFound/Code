"""
Unit tests for randomized_set.py — LeetCode 380 and 381
"""

from collections import Counter
import random

from dsa.design.randomized_set import RandomizedCollection, RandomizedSet

# same cases as Test_RandomizedSet in go/dsa/design/randomized_set_test.go


def test_set_insert_and_duplicate():
    rs = RandomizedSet()
    assert rs.insert(1)
    assert not rs.insert(1)


def test_set_remove_existing_and_missing():
    rs = RandomizedSet()
    rs.insert(1)
    assert rs.remove(1)
    assert not rs.remove(99)
    assert rs.insert(1)  # insert after remove succeeds


def test_set_get_random_returns_members():
    rs = RandomizedSet()
    rs.insert(42)
    assert all(rs.getRandom() == 42 for _ in range(10))
    rs.insert(1)
    rs.insert(2)
    assert all(rs.getRandom() in {1, 2, 42} for _ in range(20))


def test_set_remove_last_element_then_reinsert():
    rs = RandomizedSet()
    rs.insert(1)
    rs.insert(2)
    rs.remove(2)  # removes the last element
    assert rs.insert(2)


def test_set_leetcode_example():
    rs = RandomizedSet()
    assert rs.insert(1)
    assert not rs.remove(2)
    assert rs.insert(2)
    assert rs.getRandom() in {1, 2}
    assert rs.remove(1)
    assert not rs.insert(2)
    assert rs.getRandom() == 2


def test_set_matches_model():
    # as Test_RandomizedSet_matchesModel: array and indices agree after each step
    rng = random.Random(380)
    rs, model = RandomizedSet(), set()
    for step in range(3000):
        val = rng.randrange(30)
        if rng.randrange(2) == 0:
            assert rs.insert(val) == (val not in model), step
            model.add(val)
        else:
            assert rs.remove(val) == (val in model), step
            model.discard(val)
        assert sorted(rs.array) == sorted(model), step
        assert all(rs.indices[v] == i for i, v in enumerate(rs.array)), step
        assert len(rs.indices) == len(model), step


# same cases as Test_RandomizedCollection in go/dsa/design/randomized_set_test.go


def test_collection_insert_reports_new_values():
    rc = RandomizedCollection()
    assert rc.insert(1)
    assert not rc.insert(1)


def test_collection_remove_missing_and_only_copy():
    rc = RandomizedCollection()
    assert not rc.remove(99)
    rc.insert(1)
    assert rc.remove(1)
    assert not rc.remove(1)


def test_collection_remove_swaps_with_last():
    rc = RandomizedCollection()
    for val in (1, 2, 3):
        rc.insert(val)
    assert rc.remove(1)  # 3 moves into index 0
    assert sorted(rc.array) == [2, 3]
    assert all(rc.getRandom() in {2, 3} for _ in range(20))


def test_collection_remove_when_last_element_is_same_value():
    rc = RandomizedCollection()
    for val in (1, 2, 1):
        rc.insert(val)
    assert rc.remove(1)
    assert sorted(rc.array) == [1, 2]
    assert rc.indices == {1: {0}, 2: {1}}


def test_collection_leetcode_example():
    rc = RandomizedCollection()
    assert rc.insert(1)
    assert not rc.insert(1)
    assert rc.insert(2)
    assert rc.getRandom() in {1, 2}
    assert rc.remove(1)
    assert rc.getRandom() in {1, 2}
    assert sorted(rc.array) == [1, 2]


def test_collection_matches_model():
    # as Test_RandomizedCollection_matchesModel: every index points at its
    # value, and each value has one index per copy
    rng = random.Random(381)
    rc, counts = RandomizedCollection(), Counter()
    for step in range(3000):
        val = rng.randrange(8)  # few values, so the last element is often a copy
        if rng.randrange(2) == 0:
            assert rc.insert(val) == (counts[val] == 0), step
            counts[val] += 1
        else:
            assert rc.remove(val) == (counts[val] > 0), step
            if counts[val] > 0:
                counts[val] -= 1
        counts = +counts  # drop zero counts
        assert len(rc.array) == sum(counts.values()), step
        assert set(rc.indices) == set(counts), step
        for v, idxs in rc.indices.items():
            assert len(idxs) == counts[v], step
            assert all(rc.array[i] == v for i in idxs), step
