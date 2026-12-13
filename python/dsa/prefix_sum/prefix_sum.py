"""
LeetCode prefix sum problems: product of array except self, contiguous array,
subarray sum equals k, binary subarrays with sum, continuous subarray sum

translated from go/dsa/prefix_sum/prefix_sum.go
"""

from collections import Counter
from itertools import accumulate, combinations


class Solution:
    """
    238. Product of Array Except Self

    answer[i] is the product of everything left of i times everything right
    of i, so build both and multiply, with no division.

    [a, b, c, d]

    LEFT  [1      a     ab     abc]    prefix
    RIGHT [bcd    cd    d       1 ]    suffix
    ANS   [bcd    acd   abd    abc]

    Time: O(n)
    Space: O(n) for the two product arrays
    translated from go/dsa/prefix_sum/prefix_sum.go
    """

    def productExceptSelf(self, nums: list[int]) -> list[int]:
        n = len(nums)
        prefix_product_from_left = [1] * n
        prefix_product_from_right = [1] * n

        for i in range(1, n):
            prefix_product_from_left[i] = prefix_product_from_left[i - 1] * nums[i - 1]

        for i in range(n - 2, -1, -1):
            prefix_product_from_right[i] = (
                prefix_product_from_right[i + 1] * nums[i + 1]
            )

        result = []
        for i in range(0, n):
            result.append(prefix_product_from_left[i] * prefix_product_from_right[i])
        return result

    # productExceptSelfConstantSpace, the follow-up, uses O(1) extra space (the
    # output list doesn't count): build the left products in the answer itself,
    # then sweep from the right with a running product of the suffix.
    # Time: O(n)
    # Space: O(1) besides the output
    def productExceptSelfConstantSpace(self, nums: list[int]) -> list[int]:
        n = len(nums)
        prefix_product = [1] * n

        for i in range(1, n):
            prefix_product[i] = prefix_product[i - 1] * nums[i - 1]

        right = 1
        for i in range(n - 2, -1, -1):
            right *= nums[i + 1]
            prefix_product[i] *= right

        return prefix_product

    """
    525. Contiguous Array

    Count a 0 as -1 and a 1 as +1: a subarray with as many 0s as 1s then sums
    to 0, so it lies between two equal prefix sums. Keep the first index of
    each prefix sum; a repeat at i closes a subarray of length i - first.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/prefix_sum/prefix_sum.go
    """

    def findMaxLength(self, nums: list[int]) -> int:
        # first_seen[prefix_sum] = earliest index where this prefix sum occurred
        first_seen = {0: -1}  # base case: sum 0 seen before index 0
        prefix_sum = max_len = 0
        for i, num in enumerate(nums):
            prefix_sum += 1 if num else -1  # transform: 0 → -1, 1 → +1
            if prefix_sum in first_seen:
                # same prefix sum seen before → nums[first+1..i] sums to 0
                max_len = max(max_len, i - first_seen[prefix_sum])
            else:
                first_seen[prefix_sum] = i
        return max_len

    # findMaxLengthAlt keeps the same first-seen map over an explicit prefix
    # list, prefix[i] the sum of nums[:i], so index 0 holds the empty prefix in
    # place of the -1 base case. setdefault records an index only the first
    # time and returns the first one after that.
    # Time: O(n)
    # Space: O(n)
    def findMaxLengthAlt(self, nums: list[int]) -> int:
        prefix = accumulate((1 if num else -1 for num in nums), initial=0)
        first_seen: dict[int, int] = {}
        return max(i - first_seen.setdefault(s, i) for i, s in enumerate(prefix))

    """
    560. Subarray Sum Equals K

    nums[i:j] sums to k when prefix_sum[j] - prefix_sum[i] == k. Values can be
    negative, so a sliding window can't decide when to shrink; instead each
    prefix sum counts the earlier prefix sums equal to prefix_sum - k.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/prefix_sum/prefix_sum.go
    """

    def subarraySum(self, nums: list[int], k: int) -> int:
        # how many prefixes seen so far have each sum; a Counter reads a
        # missing sum as 0 without storing it
        prefix_sum_freq = Counter({0: 1})  # base case: empty prefix has sum 0
        prefix_sum = count = 0
        for num in nums:
            prefix_sum += num
            # each earlier prefix with sum prefix_sum - k starts a subarray
            # that ends here
            count += prefix_sum_freq[prefix_sum - k]
            prefix_sum_freq[prefix_sum] += 1
        return count

    # subarraySumNaive builds the prefix sums, then checks every pair.
    # Time: O(n²)
    # Space: O(n)
    def subarraySumNaive(self, nums: list[int], k: int) -> int:
        prefix_sum = accumulate(nums, initial=0)
        return sum(later - earlier == k for earlier, later in combinations(prefix_sum, 2))

    """
    930. Binary Subarrays With Sum

    Count subarrays ending at j with sum == goal:
    [0, ..., i]            prefixSum[i]
    [0, ..., ..., j]       prefixSum[j]
               delta       the subarray's sum
    prefixSum[j] - prefixSum[i] == goal, so look up prefixSum[j] - goal.
    Add prefixSum[j] to the map AFTER the lookup: before it, goal == 0 would
    also count the empty subarray.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/prefix_sum/prefix_sum.go
    """

    def numSubarraysWithSum(self, nums: list[int], goal: int) -> int:
        count_map = Counter({0: 1})
        prefix_sum = count = 0
        for num in nums:
            prefix_sum += num
            count += count_map[prefix_sum - goal]
            count_map[prefix_sum] += 1
        return count

    # numSubarraysWithSumNaive checks every pair of prefix sums.
    # Time: O(n²)
    # Space: O(n)
    def numSubarraysWithSumNaive(self, nums: list[int], goal: int) -> int:
        prefix_sum = accumulate(nums, initial=0)
        return sum(later - earlier == goal for earlier, later in combinations(prefix_sum, 2))

    """
    523. Continuous Subarray Sum

    its length is at least two, and the sum of the elements of the subarray is
    a multiple of k.

    Math: (a - b) % k == 0  ↔  a % k == b % k

    Time: O(n)
    Space: O(min(n, k)), one entry per remainder seen
    translated from go/dsa/prefix_sum/prefix_sum.go
    """

    def checkSubarraySum(self, nums: list[int], k: int) -> bool:
        # remainder -> earliest index where this remainder was seen
        remainder_to_index = {0: -1}
        prefix_sum = 0
        for i, num in enumerate(nums):
            prefix_sum += num
            first = remainder_to_index.setdefault(prefix_sum % k, i)
            if i - first >= 2:  # nums[first+1 .. i] has length i - first
                return True
        return False

    # checkSubarraySumNaive checks every pair of prefix sums at least two apart.
    # Time: O(n²)
    # Space: O(n)
    def checkSubarraySumNaive(self, nums: list[int], k: int) -> bool:
        prefix_sum = list(accumulate(nums, initial=0))
        n = len(nums)
        return any(
            (prefix_sum[j] - prefix_sum[i]) % k == 0
            for i in range(n + 1)
            for j in range(i + 2, n + 1)
        )
