"""
LeetCode bit manipulation problems

translated from go/dsa/bit_manipulation/bit_manipulation.go
"""


class Solution:
    """
    371. Sum of Two Integers

    a ^ b is the sum of each digit without carry, and a & b is the carry at
    each position. Add the carry, shifted one bit up, until none is left.

    Go's 64-bit int ends a negative sum's carry by shifting it out of the
    top. A Python int never overflows, so -1 + 1 would loop forever. This
    keeps every value in 32 bits with a mask, then reads the result back as
    a signed 32-bit number. LeetCode's operands, -1000 to 1000, fit.

    Time: O(1), at most 32 rounds Space: O(1)
    translated from go/dsa/bit_manipulation/bit_manipulation.go
    """

    def getSum(self, a: int, b: int) -> int:
        mask = 0xFFFFFFFF
        total, carry = (a ^ b) & mask, (a & b) & mask
        while carry:
            carry = (carry << 1) & mask  # shift into the next bit up
            total, carry = total ^ carry, total & carry
        return total if total <= 0x7FFFFFFF else ~(total ^ mask)  # bit 31 set: negative

    """
    191. Number of 1 Bits

    LeetCode guarantees 1 <= n <= 2^31 - 1. A negative n would never reach
    0, since >> copies the sign bit.

    Time: O(log n), one round per bit up to the highest set one Space: O(1)
    translated from go/dsa/bit_manipulation/bit_manipulation.go
    """

    def hammingWeight(self, n: int) -> int:
        count = 0
        while n:
            count += n & 1
            n >>= 1
        return count

    """
    338. Counting Bits

    i has the bits of i >> 1, plus its own lowest bit.

    Time: O(n) Space: O(1) besides the output
    translated from go/dsa/bit_manipulation/bit_manipulation.go
    """

    def countBits(self, n: int) -> list[int]:
        ans = [0] * (n + 1)
        for i in range(1, n + 1):
            ans[i] = ans[i >> 1] + (i & 1)
        return ans

    """
    268. Missing Number

    Sort, then the first index that does not hold its own value is the
    missing number; if every index does, the missing number is n.

    Time: O(n log n) Space: O(1) besides the sort; nums is sorted in place
    """

    def missingNumber(self, nums: list[int]) -> int:
        nums.sort()
        for i, num in enumerate(nums):
            if num != i:
                return i
        return len(nums)

    # XOR of 1..n with every value: a ^ a = 0 and a ^ 0 = a, so each value
    # present cancels its index, and only the missing number is left.
    # Time: O(n) Space: O(1), translated from go/dsa/bit_manipulation/bit_manipulation.go
    def missingNumberXor(self, nums: list[int]) -> int:
        ans = 0
        for i, num in enumerate(nums, start=1):
            ans ^= i ^ num
        return ans

    """
    190. Reverse Bits

    Reverses the low 32 bits of n, one bit per round:
    ans |= (n & 1) << (31 - i)

    Time: O(1), 32 rounds Space: O(1)
    translated from go/dsa/bit_manipulation/bit_manipulation.go
    """

    def reverseBits(self, n: int) -> int:
        ans = 0
        for i in range(32):
            ans |= (n & 1) << (31 - i)
            n >>= 1
        return ans
