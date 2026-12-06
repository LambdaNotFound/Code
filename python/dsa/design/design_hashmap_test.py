"""
Unit tests for design_hashmap.py — LeetCode 705 and 706
"""

import random

from dsa.design.design_hashmap import MyHashMap, MyHashSet

# same cases as Test_MyHashSet in go/dsa/design/design_hashmap_test.go


def test_set_contains_add_remove():
    s = MyHashSet()
    assert not s.contains(1)
    s.add(42)
    assert s.contains(42)
    s.add(7)
    s.remove(7)
    assert not s.contains(7)
    s.remove(99)  # removing a missing key is a no-op
    assert not s.contains(99)


def test_set_add_duplicate_is_idempotent():
    s = MyHashSet()
    s.add(5)
    s.add(5)
    s.remove(5)
    assert not s.contains(5)


def test_set_hash_collision_keys_coexist():
    s = MyHashSet()
    s.add(0)
    s.add(1009)  # same bucket as 0
    assert s.contains(0) and s.contains(1009)
    s.remove(0)
    assert not s.contains(0)
    assert s.contains(1009)


def test_set_leetcode_example():
    s = MyHashSet()
    s.add(1)
    s.add(2)
    assert s.contains(1)
    assert not s.contains(3)
    s.add(2)
    assert s.contains(2)
    s.remove(2)
    assert not s.contains(2)


def test_set_matches_builtin_set():
    rng = random.Random(705)
    s, model = MyHashSet(), set()
    for _ in range(3000):
        key = rng.choice([rng.randrange(20), rng.randrange(20) * 1009, 1_000_000])
        if rng.randrange(2) == 0:
            s.add(key)
            model.add(key)
        else:
            s.remove(key)
            model.discard(key)
        assert s.contains(key) == (key in model)


# same cases as Test_MyHashMap in go/dsa/design/design_hashmap_test.go


def test_map_get_put_update_remove():
    m = MyHashMap()
    assert m.get(1) == -1
    m.put(1, 100)
    assert m.get(1) == 100
    m.put(1, 20)
    assert m.get(1) == 20
    m.remove(1)
    assert m.get(1) == -1
    m.remove(99)  # removing a missing key is a no-op
    assert m.get(99) == -1


def test_map_hash_collision_keys_coexist():
    m = MyHashMap()
    m.put(0, 1)
    m.put(1009, 2)  # same bucket as 0
    assert (m.get(0), m.get(1009)) == (1, 2)
    m.remove(0)
    assert (m.get(0), m.get(1009)) == (-1, 2)


def test_map_leetcode_example():
    m = MyHashMap()
    m.put(1, 1)
    m.put(2, 2)
    assert m.get(1) == 1
    assert m.get(3) == -1
    m.put(2, 1)
    assert m.get(2) == 1
    m.remove(2)
    assert m.get(2) == -1


def test_map_matches_builtin_dict():
    rng = random.Random(706)
    m, model = MyHashMap(), {}
    for _ in range(3000):
        key = rng.choice([rng.randrange(20), rng.randrange(20) * 1009, 1_000_000])
        if rng.randrange(2) == 0:
            value = rng.randrange(1_000_001)
            m.put(key, value)
            model[key] = value
        else:
            m.remove(key)
            model.pop(key, None)
        assert m.get(key) == model.get(key, -1)
