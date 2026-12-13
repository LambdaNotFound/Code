"""
Unit tests for prefix_sum.py — LeetCode 238, 525, 560, 930, 523
"""

import random

import pytest

from dsa.prefix_sum.prefix_sum import Solution

PRODUCT_METHODS = ["productExceptSelf", "productExceptSelfConstantSpace"]
MAX_LENGTH_METHODS = ["findMaxLength", "findMaxLengthAlt"]
SUBARRAY_SUM_METHODS = ["subarraySum", "subarraySumNaive"]
BINARY_SUM_METHODS = ["numSubarraysWithSum", "numSubarraysWithSumNaive"]
CHECK_METHODS = ["checkSubarraySum", "checkSubarraySumNaive"]


@pytest.mark.parametrize("method", PRODUCT_METHODS)
@pytest.mark.parametrize("nums, want", [
    # LeetCode examples
    ([1, 2, 3, 4],      [24, 12, 8, 6]),
    ([-1, 1, 0, -3, 3], [0, 0, 9, 0, 0]),

    # Two elements
    ([2, 3],            [3, 2]),

    # Contains one zero — only the zero position gets a non-zero product
    ([1, 2, 0, 4],      [0, 0, 8, 0]),

    # Contains two zeros — all products are zero
    ([0, 0, 3],         [0, 0, 0]),

    # All ones
    ([1, 1, 1, 1],      [1, 1, 1, 1]),

    # Negative numbers
    ([-1, -2, -3, -4],  [-24, -12, -8, -6]),
    ([-2, -3, -4],      [12, 8, 6]),

    # Mixed sign
    ([1, -1, 1, -1],    [1, -1, 1, -1]),

    # Large values (no overflow concern in Python)
    ([100, 200, 300],   [60000, 30000, 20000]),
])
def test_product_except_self(method, nums, want):
    assert getattr(Solution(), method)(nums) == want


@pytest.mark.parametrize("method", MAX_LENGTH_METHODS)
@pytest.mark.parametrize("nums, want", [
    # same cases as Test_findMaxLength in go/dsa/prefix_sum/prefix_sum_test.go
    ([0, 1], 2),
    ([0, 1, 0], 2),
    ([0, 0, 0, 1, 1, 1], 6),
    ([0, 1, 1, 0, 1, 1, 1], 4),
    ([0, 0, 0], 0),
    ([1, 1, 1], 0),
    ([0], 0),
    ([], 0),
])
def test_find_max_length(method, nums, want):
    assert getattr(Solution(), method)(nums) == want


@pytest.mark.parametrize("method", SUBARRAY_SUM_METHODS)
@pytest.mark.parametrize("nums, k, want", [
    ([1, 1, 1], 2, 2),
    ([1, 2, 3], 3, 2),
    ([1, -1, 0], 0, 3),
    ([3, 4, 7, 2, -3, 1, 4, 2], 7, 4),
    ([5], 5, 1),
    ([5], 3, 0),
    ([0, 0, 0], 0, 6),
    ([1, 2, 3], 10, 0),
])
def test_subarray_sum(method, nums, k, want):
    assert getattr(Solution(), method)(nums, k) == want


@pytest.mark.parametrize("method", BINARY_SUM_METHODS)
@pytest.mark.parametrize("nums, goal, want", [
    ([1, 0, 1, 0, 1], 2, 4),
    ([0, 0, 0, 0, 0], 0, 15),
    ([1, 0, 1], 1, 4),
    ([1, 1, 1], 0, 0),
    ([1, 1, 1], 3, 1),
    ([1], 1, 1),
    ([0], 1, 0),
])
def test_num_subarrays_with_sum(method, nums, goal, want):
    assert getattr(Solution(), method)(nums, goal) == want


@pytest.mark.parametrize("method", CHECK_METHODS)
@pytest.mark.parametrize("nums, k, want", [
    ([23, 2, 4, 6, 7], 6, True),    # [2, 4] sums to 6
    ([23, 2, 6, 4, 7], 6, True),    # the whole array sums to 42
    ([23, 2, 6, 4, 7], 13, False),
    ([0, 0], 7, True),              # 0 is a multiple of any k
    ([0, 0], 1, True),
    ([3, 3], 3, True),
    ([6], 6, False),                # a single element is never long enough
    ([1, 2], 5, False),
    ([5, 1, 5], 5, False),          # remainder 1 repeats one index apart
    ([1, 2, 3], 3, True),
])
def test_check_subarray_sum(method, nums, k, want):
    assert getattr(Solution(), method)(nums, k) == want


# Brute forces for the random checks: each works from the problem's
# definition, summing or multiplying every subarray directly.

def product_brute(nums):
    answer = []
    for i in range(len(nums)):
        product = 1
        for j, num in enumerate(nums):
            if j != i:
                product *= num
        answer.append(product)
    return answer


def max_length_brute(nums):
    best = 0
    for i in range(len(nums)):
        zeros = ones = 0
        for j in range(i, len(nums)):
            if nums[j]:
                ones += 1
            else:
                zeros += 1
            if zeros == ones:
                best = max(best, j - i + 1)
    return best


def subarrays_summing_to(nums, k):
    count = 0
    for i in range(len(nums)):
        total = 0
        for j in range(i, len(nums)):
            total += nums[j]
            count += total == k
    return count


def check_brute(nums, k):
    for i in range(len(nums)):
        total = nums[i]
        for j in range(i + 1, len(nums)):
            total += nums[j]
            if total % k == 0:
                return True
    return False


def test_matches_brute():
    rng = random.Random(238)
    s = Solution()
    for _ in range(300):
        nums = [rng.randint(-3, 3) for _ in range(rng.randint(2, 12))]
        for method in PRODUCT_METHODS:
            assert getattr(s, method)(nums) == product_brute(nums), (method, nums)

        bits = [rng.randint(0, 1) for _ in range(rng.randint(1, 40))]
        for method in MAX_LENGTH_METHODS:
            assert getattr(s, method)(bits) == max_length_brute(bits), (method, bits)

        goal = rng.randint(0, len(bits))
        for method in BINARY_SUM_METHODS:
            assert getattr(s, method)(bits, goal) == subarrays_summing_to(bits, goal), (method, bits, goal)

        signed, k = [rng.randint(-5, 5) for _ in range(rng.randint(1, 40))], rng.randint(-10, 10)
        for method in SUBARRAY_SUM_METHODS:
            assert getattr(s, method)(signed, k) == subarrays_summing_to(signed, k), (method, signed, k)

        non_neg, mod = [rng.randint(0, 20) for _ in range(rng.randint(1, 30))], rng.randint(1, 15)
        for method in CHECK_METHODS:
            assert getattr(s, method)(non_neg, mod) == check_brute(non_neg, mod), (method, non_neg, mod)


# LeetCode-size inputs for the O(n) versions; the O(n²) ones and the brute
# forces run on a 1000-long slice.

def test_product_large():
    # n = 10^5; every prefix and suffix product fits in 32 bits: ±1s and 30 twos
    rng = random.Random(1)
    nums = [rng.choice((1, -1)) for _ in range(100_000)]
    for i in rng.sample(range(len(nums)), 30):
        nums[i] = 2
    total = 1
    for num in nums:
        total *= num
    want = [total // num for num in nums]  # exact: no zeros, num divides total
    for method in PRODUCT_METHODS:
        assert getattr(Solution(), method)(nums) == want

    # one zero: every answer is 0 except at the zero
    zero_at = rng.randrange(len(nums))
    want = [0] * len(nums)
    want[zero_at] = total // nums[zero_at]
    nums[zero_at] = 0
    for method in PRODUCT_METHODS:
        assert getattr(Solution(), method)(nums) == want


def test_find_max_length_large():
    n = 100_000
    nums = [0] * (n // 2) + [1] * (n // 2)
    for method in MAX_LENGTH_METHODS:
        assert getattr(Solution(), method)(nums) == n
    rng = random.Random(2)
    nums = [rng.randint(0, 1) for _ in range(n)]
    assert Solution().findMaxLength(nums) == Solution().findMaxLengthAlt(nums)
    assert Solution().findMaxLength(nums[:1000]) == max_length_brute(nums[:1000])


def test_subarray_sum_large():
    n = 20_000
    assert Solution().subarraySum([0] * n, 0) == n * (n + 1) // 2  # every subarray
    rng = random.Random(3)
    nums = [rng.randint(-1000, 1000) for _ in range(n)]
    short = nums[:1000]
    assert Solution().subarraySum(short, 7) == subarrays_summing_to(short, 7)
    assert Solution().subarraySumNaive(short, 7) == subarrays_summing_to(short, 7)
    assert Solution().subarraySum(nums, 7) >= Solution().subarraySum(short, 7)


def test_num_subarrays_with_sum_large():
    n = 30_000
    assert Solution().numSubarraysWithSum([0] * n, 0) == n * (n + 1) // 2
    assert Solution().numSubarraysWithSum([1] * n, n) == 1
    assert Solution().numSubarraysWithSum([1] * n, 100) == n - 99
    rng = random.Random(4)
    short = [rng.randint(0, 1) for _ in range(1000)]
    assert Solution().numSubarraysWithSum(short, 40) == subarrays_summing_to(short, 40)
    assert Solution().numSubarraysWithSumNaive(short, 40) == subarrays_summing_to(short, 40)


def test_check_subarray_sum_large():
    n = 100_000
    # sums of 1s are lengths 2..n: only the whole array is a multiple of n
    assert Solution().checkSubarraySum([1] * n, n)
    assert not Solution().checkSubarraySum([1] * n, n + 1)
    # sums reach 10^14; 2^31-1 is prime and divides no L·10^9 for L <= n
    assert not Solution().checkSubarraySum([10**9] * n, 2**31 - 1)
    rng = random.Random(5)
    short = [rng.randint(0, 10**9) for _ in range(1000)]
    assert Solution().checkSubarraySum(short, 2**31 - 1) == check_brute(short, 2**31 - 1)
