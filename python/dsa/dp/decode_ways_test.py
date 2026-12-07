"""
Unit tests for decode_ways.py — LeetCode 91
"""

import random

import pytest

from dsa.dp.decode_ways import Solution

METHODS = ["numDecodings", "numDecodingsNaive", "numDecodingsTopDownMemo"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("s, want", [
    # same cases as Test_numDecodings in go/dsa/dp/decode_ways_test.go
    ("12",    2),  # "AB" or "L"
    ("226",   3),  # "BZ", "VF", "BBF"
    ("06",    0),  # 0 maps to no letter
    ("1",     1),
    ("9",     1),
    ("00",    0),
    ("10",    1),  # only "J"
    ("26",    2),  # "BF" or "Z"
    ("27",    1),  # only "BG": 27 > 26
    ("11106", 2),  # "AAJF" or "KJF"
    ("1111",  5),
])
def test_num_decodings(method, s, want):
    assert getattr(Solution(), method)(s) == want


def test_num_decodings_versions_agree():
    rng = random.Random(91)
    digits = "0112222333456789"  # more 1s and 2s, so two-digit codes are common
    for _ in range(300):
        s = "".join(rng.choice(digits) for _ in range(rng.randint(1, 18)))  # short for the naive version
        want = Solution().numDecodingsNaive(s)
        assert Solution().numDecodings(s) == want, s
        assert Solution().numDecodingsTopDownMemo(s) == want, s


def test_num_decodings_longest_string():
    # LeetCode's longest string, 100 characters, kept to an answer that fits
    # in 32 bits: forty 1s decode in Fib(41) ways, and each "10" in one
    s = "1" * 40 + "10" * 30
    assert Solution().numDecodings(s) == 165_580_141
    assert Solution().numDecodingsTopDownMemo(s) == 165_580_141
