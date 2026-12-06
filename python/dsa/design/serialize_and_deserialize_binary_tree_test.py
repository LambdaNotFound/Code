"""
Unit tests for serialize_and_deserialize_binary_tree.py — LeetCode 297
"""

import random

import pytest

from dsa.design.serialize_and_deserialize_binary_tree import Codec
from dsa.utils import build_tree, tree_to_vals

PAIRS = [("serialize", "deserialize"), ("serializeClaude", "deserializeClaude")]

TREES = [
    # same trees as Test_Codec and Test_CodecClaude in
    # go/dsa/design/serialize_deserialize_test.go, in LeetCode's format
    [],
    [1],
    [1, 2, 3],
    [1, 2, None, 3],                 # left-skewed
    [1, None, 2, None, 3],           # right-skewed
    [1, 2, 3, None, None, 4, 5],     # LeetCode's example
    [-1, -2, -3],

    [0],
    [1, None, 2, 3],                 # a missing child before a present one
    [-1000, 1000, None, None, -1000],  # LeetCode's value limits
]


@pytest.mark.parametrize("serialize, deserialize", PAIRS)
@pytest.mark.parametrize("vals", TREES)
def test_round_trip(serialize, deserialize, vals):
    codec = Codec()
    data = getattr(codec, serialize)(build_tree(vals))
    assert tree_to_vals(getattr(codec, deserialize)(data)) == vals


@pytest.mark.parametrize("serialize, deserialize", PAIRS)
def test_random_trees_round_trip(serialize, deserialize):
    rng = random.Random(297)
    codec = Codec()
    for _ in range(200):
        vals = [rng.randrange(-5, 5) if rng.random() < 0.7 else None
                for _ in range(rng.randrange(1, 30))]
        vals[0] = 0
        root = build_tree(vals)
        want = tree_to_vals(root)
        got = getattr(codec, deserialize)(getattr(codec, serialize)(root))
        assert tree_to_vals(got) == want


@pytest.mark.parametrize("deserialize", ["deserialize", "deserializeClaude"])
def test_reads_leetcode_format(deserialize):
    root = getattr(Codec(), deserialize)("1,2,3,null,null,4,5")
    assert tree_to_vals(root) == [1, 2, 3, None, None, 4, 5]


def test_empty_tree_encodings():
    codec = Codec()
    assert codec.serialize(None) == ""
    assert codec.serializeClaude(None) == "null"
