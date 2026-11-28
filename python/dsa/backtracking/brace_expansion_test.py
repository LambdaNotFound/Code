"""
Unit tests for brace_expansion.py — LeetCode 1087: Brace Expansion
"""

import pytest

from dsa.backtracking.brace_expansion import Solution

METHODS = ["expand", "expandProduct"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("s, want", [
    # same cases as Test_expand in go/dsa/backtracking/brace_expansion_test.go;
    # the order is part of the answer, so these compare exactly
    ("{a,b}c{d,e}f",      ["acdf", "acef", "bcdf", "bcef"]),
    ("abcd",              ["abcd"]),
    ("a",                 ["a"]),
    ("{a,b,c}",           ["a", "b", "c"]),
    ("{c,a,b}",           ["a", "b", "c"]),
    ("{a,b}{c,d}",        ["ac", "ad", "bc", "bd"]),
    ("{a,b,c}{d,e}{f,g}", ["adf", "adg", "aef", "aeg", "bdf", "bdg", "bef", "beg",
                           "cdf", "cdg", "cef", "ceg"]),
    ("{a,b,c}d{e,f}",     ["ade", "adf", "bde", "bdf", "cde", "cdf"]),
    ("{b,a}x{d,c}",       ["axc", "axd", "bxc", "bxd"]),
    ("xyz",               ["xyz"]),
])
def test_expand(method, s, want):
    assert getattr(Solution(), method)(s) == want
