"""Bit tricks: clearing the lowest set bit, counting bits with DP, XOR
cancellation, reversing bits, and addition without +.

Python ints are unbounded: there is no 32-bit wraparound, so ~x == -x - 1
and a negative number has infinitely many leading 1s. Mask with 0xFFFFFFFF
whenever a problem assumes 32 bits (190, 371). int.bit_count() (3.10+) is
the built-in popcount.
"""

MASK32 = 0xFFFFFFFF


def hamming_weight(x: int) -> int:
    """Set bits, one loop per set bit (Kernighan). 191, 231, 461.

    >>> hamming_weight(0b1011), hamming_weight(0xFFFFFFFD), (0b1011).bit_count()
    (3, 31, 3)
    """
    n = 0
    while x:
        x &= x - 1  # clears the lowest set bit
        n += 1
    return n


def count_bits(n: int) -> list[int]:
    """Set-bit count of every i in [0, n]: res[i >> 1] + (i & 1). 338.

    >>> count_bits(5)
    [0, 1, 1, 2, 1, 2]
    """
    res = [0] * (n + 1)
    for i in range(1, n + 1):
        res[i] = res[i >> 1] + (i & 1)
    return res


def missing_number(nums: list[int]) -> int:
    """The one value of [0, n] absent from nums; XOR cancels pairs. 268, 136.

    >>> missing_number([3, 0, 1]), missing_number([9, 6, 4, 2, 3, 5, 7, 0, 1])
    (2, 8)
    """
    x = len(nums)
    for i, v in enumerate(nums):
        x ^= i ^ v
    return x


def reverse_bits(x: int) -> int:
    """Reverse the 32 bits of x. 190.

    >>> reverse_bits(0b00000010100101000001111010011100)
    964176192
    """
    r = 0
    for _ in range(32):
        r = (r << 1) | (x & 1)
        x >>= 1
    return r


def get_sum(a: int, b: int) -> int:
    """a + b without + or -, emulating 32-bit two's complement. 371.

    XOR is the sum without carries, (a & b) << 1 is the carries. Without
    the mask, a negative operand makes the carry loop run forever.

    >>> get_sum(2, 3), get_sum(-2, 3), get_sum(-5, -7)
    (5, 1, -12)
    """
    a, b = a & MASK32, b & MASK32
    while b:
        a, b = (a ^ b) & MASK32, ((a & b) << 1) & MASK32
    return a if a <= 0x7FFFFFFF else ~(a ^ MASK32)  # back to a signed int


def lowest_set_bit(x: int) -> int:
    """Isolate the lowest set bit: x & -x. Fenwick trees, 260.

    >>> lowest_set_bit(12), lowest_set_bit(7)
    (4, 1)
    """
    return x & -x
