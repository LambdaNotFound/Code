"""
Unit tests for encode_decode.py — LeetCode 271
"""

import pytest

from dsa.design.encode_decode import Codec


@pytest.mark.parametrize("strs", [
    # same cases as Test_EncodeDecodeStrings in go/dsa/design/encode_decode_test.go
    ["neet", "code", "love", "you"],
    ["Hello", "World"],
    ["", ""],
    ["hello"],
    ["a#b", "c#d"],
    ["10hello", "world"],
    [],
    [""],
    ["hello world", "foo#bar", "3#abc"],
    ["abcdefghijklmnop", "x"],
    ["\x00\x01#\xff", "#", "##", "0#"],

    ["x" * 200],  # a three-digit length
])
def test_round_trip(strs):
    codec = Codec()
    assert codec.decode(codec.encode(strs)) == strs


@pytest.mark.parametrize("strs, want", [
    # same cases as Test_Encode_format
    (["Hello", "World"], "5#Hello5#World"),
    (["", "a#b"],        "0#3#a#b"),
    ([],                 ""),
])
def test_encode_format(strs, want):
    assert Codec().encode(strs) == want
