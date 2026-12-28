import sys, os
sys.path.insert(0, os.path.dirname(__file__))

import random

import pytest
from rippling_snapshot_map import SnapMap, SnapMap2


@pytest.fixture(params=[SnapMap, SnapMap2])
def m(request):
    return request.param()


class TestBasicMapOps:
    def test_put_and_get(self, m):
        m.put("a", 1)
        assert m.get("a") == 1

    def test_put_overwrites(self, m):
        m.put("a", 1)
        m.put("a", 2)
        assert m.get("a") == 2

    def test_get_missing_key_raises(self, m):
        with pytest.raises(KeyError):
            m.get("x")

    def test_delete_removes_key(self, m):
        m.put("a", 1)
        m.delete("a")
        with pytest.raises(KeyError):
            m.get("a")

    def test_delete_missing_key_raises(self, m):
        with pytest.raises(KeyError):
            m.delete("x")


class TestTakeSnapshot:
    def test_snap_ids_start_at_zero(self, m):
        assert m.take_snapshot() == 0

    def test_snap_ids_increment(self, m):
        assert m.take_snapshot() == 0
        assert m.take_snapshot() == 1
        assert m.take_snapshot() == 2

    def test_snapshot_captures_current_state(self, m):
        m.put("a", 10)
        snap = m.take_snapshot()
        assert m.get("a", snap) == 10

    def test_snapshot_is_immutable_after_put(self, m):
        m.put("a", 10)
        snap = m.take_snapshot()
        m.put("a", 99)
        assert m.get("a", snap) == 10   # snapshot unchanged
        assert m.get("a") == 99         # current map updated

    def test_snapshot_is_immutable_after_delete(self, m):
        m.put("a", 10)
        snap = m.take_snapshot()
        m.delete("a")
        assert m.get("a", snap) == 10   # still visible in snapshot
        with pytest.raises(KeyError):
            m.get("a")                  # gone from current map

    def test_snapshot_of_empty_map(self, m):
        snap = m.take_snapshot()
        with pytest.raises(KeyError):
            m.get("a", snap)

    def test_multiple_snapshots_are_independent(self, m):
        m.put("a", 1)
        snap0 = m.take_snapshot()
        m.put("a", 2)
        snap1 = m.take_snapshot()
        assert m.get("a", snap0) == 1
        assert m.get("a", snap1) == 2

    def test_get_invalid_snap_id_raises(self, m):
        with pytest.raises(KeyError):
            m.get("a", 99)

    def test_get_snap_id_not_taken_yet_raises(self, m):
        m.put("a", 1)
        snap = m.take_snapshot()
        for unknown in (-1, snap + 1, 99):
            with pytest.raises(KeyError):
                m.get("a", unknown)

    def test_key_deleted_before_a_snapshot_is_missing_from_it(self, m):
        m.put("a", 1)
        before = m.take_snapshot()
        m.delete("a")
        deleted = m.take_snapshot()
        later = m.take_snapshot()
        m.put("a", 2)
        back = m.take_snapshot()
        assert m.get("a", before) == 1
        for snap in (deleted, later):
            with pytest.raises(KeyError):
                m.get("a", snap)
        assert m.get("a", back) == 2

    def test_get_missing_key_in_snapshot_raises(self, m):
        snap = m.take_snapshot()
        with pytest.raises(KeyError):
            m.get("missing", snap)


# SnapMap copies the whole map at each snapshot, so it is the oracle for
# SnapMap2, which stores only each key's changes.
def test_both_versions_agree():
    def read(m, k, snap_id):
        try:
            return m.get(k, snap_id)
        except KeyError:
            return None

    rng = random.Random(1)
    for _ in range(200):
        full, deltas = SnapMap(), SnapMap2()
        for step in range(30):
            k = rng.choice("abc")
            action = rng.choice(["put", "put", "delete", "snapshot"])
            if action == "put":
                full.put(k, step)
                deltas.put(k, step)
            elif action == "snapshot":
                assert full.take_snapshot() == deltas.take_snapshot()
            elif read(full, k, None) is not None:
                full.delete(k)
                deltas.delete(k)
        for k in "abc":
            for snap_id in [None, *range(-1, 32)]:
                assert read(full, k, snap_id) == read(deltas, k, snap_id)
