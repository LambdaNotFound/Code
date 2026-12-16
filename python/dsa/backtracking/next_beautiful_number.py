"""
LeetCode backtracking problem: next greater numerically balanced number
"""

from bisect import bisect_right
from collections import Counter


class Solution:
    """
    2048. Next Greater Numerically Balanced Number
    An integer x is numerically balanced if every digit d in it occurs exactly
    d times. Return the smallest numerically balanced number strictly greater
    than n, for 0 <= n <= 10^6.

    Input: n = 1000
    Output: 1333

    Backtracking
        1224444 is balanced, so the answer has at most 7 digits, and only the
        digits 1-7 can appear in it. Build numbers digit by digit, using digit
        d at most d times. owed counts the digits the number still needs: for
        each digit d in use, d minus its count. A number is balanced when owed
        is 0, and a prefix whose owed no longer fits in 7 digits is cut. That
        cut takes the search from 656,082 calls down to 787.
        Collect the 278 balanced numbers, sort them, and binary search for the
        first one above n.

    Time: O(1), a fixed 787 calls and 278 numbers whatever n is
    Space: O(1), for the same reason
    """

    def nextBeautifulNumber(self, n: int) -> int:
        max_digits = 7
        count = [0] * (max_digits + 1)  # count[d]: copies of digit d used so far
        nums = []

        def generate(num: int, length: int, owed: int) -> None:
            if num > 0 and owed == 0:
                nums.append(num)
            for d in range(1, max_digits + 1):
                if count[d] == d:
                    continue
                next_owed = owed + d - 1 if count[d] == 0 else owed - 1
                if length + 1 + next_owed > max_digits:
                    continue  # the digits still owed no longer fit
                count[d] += 1
                generate(num * 10 + d, length + 1, next_owed)
                count[d] -= 1

        generate(0, 0, 0)
        nums.sort()
        return nums[bisect_right(nums, n)]

    # nextBeautifulNumberNaive tests each number above n in turn. The answer is
    # at most 1224444, so it tries at most about 560,000 numbers (n = 666666).
    # Time: O((answer - n) × digits)
    # Space: O(1)
    def nextBeautifulNumberNaive(self, n: int) -> int:
        x = n + 1
        while True:
            count = Counter(str(x))
            if all(count[d] == int(d) for d in count):
                return x
            x += 1
