"""
Unit tests for two_pointers.py — LeetCode 11, 15, 16, 167, 75, 977, 283,
27 and 408
"""

import random
from collections import Counter

import pytest

from dsa.two_pointers.two_pointers import Solution


def max_area_brute(height: list[int]) -> int:
    return max(min(height[i], height[j]) * (j - i)
               for i in range(len(height)) for j in range(i + 1, len(height)))


def three_sum_brute(nums: list[int]) -> list[list[int]]:
    """Every pair against a count of the values after it; distinct sorted
    triplets, in sorted order."""
    seen = set()
    for i in range(len(nums)):
        later = set()
        for j in range(len(nums) - 1, i, -1):
            if -nums[i] - nums[j] in later:
                seen.add(tuple(sorted((nums[i], nums[j], -nums[i] - nums[j]))))
            later.add(nums[j])
    return sorted(list(t) for t in seen)


def closest_distance_brute(nums: list[int], target: int) -> int:
    n = len(nums)
    return min(abs(nums[i] + nums[j] + nums[k] - target)
               for i in range(n) for j in range(i + 1, n) for k in range(j + 1, n))


def abbreviations(word: str) -> set[str]:
    """Every valid abbreviation: each run of replaced letters becomes its
    length, and two runs are never adjacent."""
    out = set()

    def build(i: int, acc: str, after_number: bool) -> None:
        if i == len(word):
            out.add(acc)
            return
        build(i + 1, acc + word[i], False)
        if not after_number:
            for j in range(i + 1, len(word) + 1):
                build(j, acc + str(j - i), True)

    build(0, "", False)
    return out


@pytest.mark.parametrize("height, want", [
    # same cases as Test_maxArea in go/dsa/two_pointers/two_pointers_test.go
    ([1, 8, 6, 2, 5, 4, 8, 3, 7], 49),
    ([1, 1], 1),
    ([0, 5, 5], 5),
    ([1, 10, 10, 1], 10),
])
def test_maxArea(height, want):
    assert Solution().maxArea(height) == want


@pytest.mark.parametrize("numbers, target, want", [
    # same cases as Test_twoSum in go/dsa/two_pointers/two_pointers_test.go
    ([2, 7, 11, 15], 9, [1, 2]),
    ([2, 3, 4], 6, [1, 3]),
    ([-1, 0], -1, [1, 2]),
    ([1, 2, 3, 4, 9], 10, [1, 5]),
])
def test_twoSum(numbers, target, want):
    assert Solution().twoSum(numbers, target) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_threeSum in go/dsa/two_pointers/two_pointers_test.go
    ([-1, 0, 1, 2, -1, -4], [[-1, -1, 2], [-1, 0, 1]]),
    ([0, 1, 1], []),
    ([0, 0, 0], [[0, 0, 0]]),
    ([-2, 0, 0, 2, 2, -2, 0], [[-2, 0, 2], [0, 0, 0]]),
])
def test_threeSum(nums, want):
    assert sorted(Solution().threeSum(nums)) == want


@pytest.mark.parametrize("nums, target, want", [
    # same cases as Test_threeSumClosest in go/dsa/two_pointers/two_pointers_test.go
    ([-1, 2, 1, -4], 1, 2),
    ([0, 0, 0], 1, 0),
    ([1, 2, 3, 4], 9, 9),
    ([1, 1, 1, 1], 100, 3),
])
def test_threeSumClosest(nums, target, want):
    assert Solution().threeSumClosest(nums, target) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_sortColors in go/dsa/two_pointers/two_pointers_test.go
    ([2, 0, 2, 1, 1, 0], [0, 0, 1, 1, 2, 2]),
    ([2, 0, 1], [0, 1, 2]),
    ([1], [1]),
    ([2, 2, 2], [2, 2, 2]),
])
def test_sortColors(nums, want):
    Solution().sortColors(nums)
    assert nums == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_sortedSquares in go/dsa/two_pointers/two_pointers_test.go
    ([-4, -1, 0, 3, 10], [0, 1, 9, 16, 100]),
    ([-7, -3, 2, 3, 11], [4, 9, 9, 49, 121]),
    ([-3, -2, -1], [1, 4, 9]),
    ([-5], [25]),
])
def test_sortedSquares(nums, want):
    assert Solution().sortedSquares(nums) == want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_moveZeroes in go/dsa/two_pointers/two_pointers_test.go
    ([0, 1, 0, 3, 12], [1, 3, 12, 0, 0]),
    ([0], [0]),
    ([1, 2], [1, 2]),
    ([1, 0, 0], [1, 0, 0]),
])
def test_moveZeroes(nums, want):
    Solution().moveZeroes(nums)
    assert nums == want


@pytest.mark.parametrize("nums, val, want", [
    # same cases as Test_removeElement in go/dsa/two_pointers/two_pointers_test.go
    ([3, 2, 2, 3], 3, [2, 2]),
    ([0, 1, 2, 2, 3, 0, 4, 2], 2, [0, 1, 3, 0, 4]),
    ([], 1, []),
    ([4, 4], 4, []),
])
def test_removeElement(nums, val, want):
    k = Solution().removeElement(nums, val)
    assert sorted(nums[:k]) == sorted(want)


@pytest.mark.parametrize("word, abbr, want", [
    # same cases as Test_validWordAbbreviation in go/dsa/two_pointers/two_pointers_test.go
    ("internationalization", "i12iz4n", True),
    ("apple", "a2e", False),
    ("substitution", "12", True),
    ("substitution", "s010n", False),
    ("a", "0a", False),
    ("hi", "h2", False),
    ("substitution", "sub4u4", True),
    ("word", "word", True),
])
def test_validWordAbbreviation(word, abbr, want):
    assert Solution().validWordAbbreviation(word, abbr) == want


def test_two_pointers_matches_brute():
    rng = random.Random(1)
    sol = Solution()

    def ints(n: int, lo: int, hi: int) -> list[int]:
        return [rng.randint(lo, hi) for _ in range(n)]

    for _ in range(3000):
        height = ints(rng.randint(2, 10), 0, 9)
        assert sol.maxArea(height) == max_area_brute(height), height

        nums = ints(rng.randint(3, 10), -4, 4)
        assert sorted(sol.threeSum(nums)) == three_sum_brute(nums), nums

        nums, target = ints(rng.randint(3, 8), -10, 10), rng.randint(-30, 30)
        got = sol.threeSumClosest(nums, target)
        assert abs(got - target) == closest_distance_brute(nums, target), (nums, target)

        # 167: a pair is planted, so one exists; any pair found must sum right
        numbers = sorted(ints(rng.randint(2, 10), -10, 10))
        i = rng.randrange(len(numbers) - 1)
        j = rng.randrange(i + 1, len(numbers))
        target = numbers[i] + numbers[j]
        a, b = sol.twoSum(numbers, target)
        assert a < b and numbers[a - 1] + numbers[b - 1] == target, (numbers, target)

        colors = ints(rng.randint(1, 12), 0, 2)
        want = sorted(colors)
        sol.sortColors(colors)
        assert colors == want

        nums = sorted(ints(rng.randint(1, 10), -10, 10))
        assert sol.sortedSquares(nums) == sorted(x * x for x in nums), nums

        nums = ints(rng.randint(1, 10), 0, 3)
        want = [x for x in nums if x] + [0] * nums.count(0)
        sol.moveZeroes(nums)
        assert nums == want

        nums, val = ints(rng.randint(0, 10), 0, 3), rng.randint(0, 3)
        want = Counter(x for x in nums if x != val)
        k = sol.removeElement(nums, val)
        assert Counter(nums[:k]) == want


def test_validWordAbbreviation_matches_brute():
    rng = random.Random(2)
    sol = Solution()
    for _ in range(1000):
        word = "".join(rng.choice("ab") for _ in range(rng.randint(1, 6)))
        valid = abbreviations(word)
        for abbr in valid:
            assert sol.validWordAbbreviation(word, abbr), (word, abbr)
        # random strings of letters and small digits: true only if valid
        for _ in range(10):
            abbr = "".join(rng.choice("ab0123") for _ in range(rng.randint(1, 5)))
            assert sol.validWordAbbreviation(word, abbr) == (abbr in valid), (word, abbr)


def test_two_pointers_large_inputs():
    rng = random.Random(3)
    sol = Solution()

    # 11: 10^5 heights up to 10^4; the two tallest lines at the ends win
    height = [rng.randint(0, 9999) for _ in range(100000)]
    height[0] = height[-1] = 10000
    assert sol.maxArea(height) == 10000 * 99999
    small = [rng.randint(0, 10000) for _ in range(1000)]
    assert sol.maxArea(small) == max_area_brute(small)

    # 15: 3000 numbers in [-10^5, 10^5], and 3000 zeros
    nums = [rng.randint(-100000, 100000) for _ in range(3000)]
    assert sorted(sol.threeSum(nums)) == three_sum_brute(nums)
    assert sol.threeSum([0] * 3000) == [[0, 0, 0]]

    # 16: 500 numbers in [-1000, 1000]; the brute force checks 150 of them
    nums = [rng.randint(-1000, 1000) for _ in range(150)]
    assert abs(sol.threeSumClosest(nums, 1234) - 1234) == closest_distance_brute(nums, 1234)
    nums = [rng.randint(-1000, 1000) for _ in range(500)]
    got = sol.threeSumClosest(nums, -9999)
    assert got == sum(sorted(nums)[:3])  # far below every sum: the three smallest

    # 167: 3·10^4 numbers in [-1000, 1000]; only 3 + 7 makes 10
    numbers = [-1000] * 14999 + [3, 7] + [1000] * 14999
    assert sol.twoSum(numbers, 10) == [15000, 15001]

    # 977, 283: 10^4 numbers; 75: 300 colors
    nums = sorted(rng.randint(-10000, 10000) for _ in range(10000))
    assert sol.sortedSquares(nums) == sorted(x * x for x in nums)
    nums = [rng.randint(0, 2) for _ in range(10000)]
    want = [x for x in nums if x] + [0] * nums.count(0)
    sol.moveZeroes(nums)
    assert nums == want
    colors = [rng.randint(0, 2) for _ in range(300)]
    want = sorted(colors)
    sol.sortColors(colors)
    assert colors == want

    # 408: a 20-letter word
    assert sol.validWordAbbreviation("internationalization", "20")
    assert sol.validWordAbbreviation("internationalization", "i18n")
    assert sol.validWordAbbreviation("internationalization", "i19")
    assert not sol.validWordAbbreviation("internationalization", "i20")  # 21 letters
