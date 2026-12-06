"""
Unit tests for key_value_store.py, the transactional key-value store
"""

import pytest

from dsa.design.key_value_store import KVStore

# same cases as the Test_KVStore_* tests in go/dsa/design/key_value_store_test.go;
# Go's (value, ok) pair is a value or None here


def test_get_missing_key():
    assert KVStore().get("x") is None


def test_set_get_overwrite():
    kv = KVStore()
    kv.set("x", "hello")
    assert kv.get("x") == "hello"
    kv.set("x", "second")
    assert kv.get("x") == "second"


def test_delete_removes_key():
    kv = KVStore()
    kv.set("x", "hello")
    kv.delete("x")
    assert kv.get("x") is None
    assert "x" not in kv.base
    kv.delete("missing")  # deleting a missing key is a no-op
    assert kv.get("missing") is None


def test_empty_string_is_a_value_not_a_delete():
    kv = KVStore()
    kv.set("x", "")
    assert kv.get("x") == ""


def test_rollback_discards_changes_and_undoes_a_delete():
    kv = KVStore()
    kv.set("x", "base")
    kv.set("y", "base")
    kv.begin()
    kv.set("x", "txn")
    kv.delete("y")
    assert (kv.get("x"), kv.get("y")) == ("txn", None)
    kv.rollback()
    assert (kv.get("x"), kv.get("y")) == ("base", "base")


@pytest.mark.parametrize("method", ["commit", "rollback"])
def test_no_active_transaction_raises(method):
    with pytest.raises(RuntimeError):
        getattr(KVStore(), method)()


def test_commit_merges_into_base():
    kv = KVStore()
    kv.set("x", "base")
    kv.begin()
    kv.set("x", "txn")
    kv.commit()
    assert kv.get("x") == "txn"
    assert kv.layers == []


def test_commit_applies_a_delete_to_base():
    kv = KVStore()
    kv.set("x", "base")
    kv.begin()
    kv.delete("x")
    kv.commit()
    assert kv.get("x") is None
    assert "x" not in kv.base


def test_set_after_delete_in_one_transaction_keeps_the_value():
    kv = KVStore()
    kv.set("x", "base")
    kv.begin()
    kv.delete("x")
    kv.set("x", "again")
    kv.commit()
    assert kv.get("x") == "again"


def test_layer_shadows_base_during_txn():
    kv = KVStore()
    kv.set("a", "1")
    kv.begin()
    kv.set("b", "2")
    assert (kv.get("a"), kv.get("b")) == ("1", "2")


def test_nested_commit_merges_inner_into_outer():
    kv = KVStore()
    kv.set("a", "1")
    kv.begin()
    kv.set("a", "2")
    kv.begin()
    kv.set("a", "3")
    kv.commit()
    assert kv.get("a") == "3"
    assert len(kv.layers) == 1
    kv.commit()
    assert kv.get("a") == "3"
    assert kv.layers == []


def test_rollback_inner_keeps_outer_layer():
    kv = KVStore()
    kv.begin()
    kv.set("x", "outer")
    kv.begin()
    kv.set("x", "inner")
    kv.rollback()
    assert kv.get("x") == "outer"
    assert len(kv.layers) == 1


def test_delete_committed_into_outer_layer_is_undone_by_its_rollback():
    kv = KVStore()
    kv.set("x", "base")
    kv.begin()
    kv.begin()
    kv.delete("x")
    kv.commit()  # the delete mark moves to the outer layer
    assert kv.get("x") is None
    kv.rollback()  # drops the outer layer, mark and all
    assert kv.get("x") == "base"
