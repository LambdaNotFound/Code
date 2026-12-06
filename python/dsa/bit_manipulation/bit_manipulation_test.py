"""
Unit tests for bit_manipulation.py — LeetCode 371, 191, 338, 268 and 190
"""

import pytest

from dsa.bit_manipulation.bit_manipulation import Solution


@pytest.mark.parametrize("a, b, want", [
    # same cases as Test_getSum in go/dsa/bit_manipulation/bit_manipulation_test.go
    (3, 5, 8),
    (1, 2, 3),
    (7, 0, 7),
    (0, 9, 9),
    (0, 0, 0),
    (-3, 5, 2),
    (4, -1, 3),
    (-2, -3, -5),
    (1000, 2000, 3000),
    (15, 1, 16),
    (-1, 1, 0),           # loops forever without the 32-bit mask
    (-1000, 1000, 0),
    (-1000, -1000, -2000),

    (-1, -1, -2),
    (1000, -1000, 0),
])
def test_getSum(a, b, want):
    assert Solution().getSum(a, b) == want


@pytest.mark.parametrize("n, want", [
    # same cases as Test_hammingWeight in go/dsa/bit_manipulation/bit_manipulation_test.go
    (0, 0),
    (1, 1),
    (2, 1),
    (3, 2),
    (7, 3),
    (8, 1),
    (0xFF, 8),
    (0xFFFF, 16),
    (1024, 1),
    (0b10101010, 4),
    (11, 3),
    (128, 1),
    (2147483645, 30),

    (2**31 - 1, 31),
])
def test_hammingWeight(n, want):
    assert Solution().hammingWeight(n) == want


@pytest.mark.parametrize("n, want", [
    # same cases as Test_countBits in go/dsa/bit_manipulation/bit_manipulation_test.go
    (0,  [0]),
    (1,  [0, 1]),
    (2,  [0, 1, 1]),
    (5,  [0, 1, 1, 2, 1, 2]),
    (8,  [0, 1, 1, 2, 1, 2, 2, 3, 1]),
    (13, [0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3]),
])
def test_countBits(n, want):
    assert Solution().countBits(n) == want


def test_countBits_agrees_with_bin():
    assert Solution().countBits(1000) == [bin(i).count("1") for i in range(1001)]


@pytest.mark.parametrize("method", ["missingNumber", "missingNumberXor"])
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_missingNumber in go/dsa/bit_manipulation/bit_manipulation_test.go
    ([3, 0, 1],                    2),
    ([0, 1],                       2),
    ([9, 6, 4, 2, 3, 5, 7, 0, 1], 8),
    ([1],                          0),
    ([0],                          1),
    ([0, 1, 2, 3, 4],              5),
    ([0, 1, 3, 4, 5],              2),
])
def test_missingNumber(method, nums, want):
    # a copy: missingNumber sorts its input
    assert getattr(Solution(), method)(list(nums)) == want


@pytest.mark.parametrize("n, want", [
    # same cases as Test_reverseBits in go/dsa/bit_manipulation/bit_manipulation_test.go
    (1,          1 << 31),
    (0,          0),
    (43261596,   964176192),
    (0xFFFFFFFF, 0xFFFFFFFF),
    (1 << 31,    1),
    (2147483644, 1073741822),  # LeetCode example 2: 0x7FFFFFFC → 0x3FFFFFFE
])
def test_reverseBits(n, want):
    assert Solution().reverseBits(n) == want
