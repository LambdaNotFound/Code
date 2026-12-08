"""
LeetCode math problems: pow(x, n)

translated from go/dsa/math/pow.go
"""


class Solution:
    """
    50. Pow(x, n)

    Binary exponentiation: x^n is the product of x^(2^k) over the set bits k of
    n. Each step multiplies x into the result when n's lowest bit is set, then
    squares x and shifts n right. A negative n inverts x first; Python's ints
    don't overflow, so -n is safe at n = -2³¹. The built-in x ** n does this in C.

    Time: O(log n)
    Space: O(1)
    translated from go/dsa/math/pow.go
    """

    def myPow(self, x: float, n: int) -> float:
        if n < 0:
            x, n = 1 / x, -n
        result = 1.0
        while n:
            if n & 1:
                result *= x  # current bit is set: multiply in x
            x *= x  # square x for the next bit
            n >>= 1
        return result

    # myPowRecursive halves n the same way: x^n = (x^(n/2))², times x when n
    # is odd. Each call computes the half power once and squares it.
    # Time: O(log n)
    # Space: O(log n) for the call stack, 32 frames at LeetCode's limits
    def myPowRecursive(self, x: float, n: int) -> float:
        if n < 0:
            x, n = 1 / x, -n

        def power(n: int) -> float:
            if n == 0:
                return 1.0
            half = power(n >> 1)
            return half * half * x if n & 1 else half * half

        return power(n)
