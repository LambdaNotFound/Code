"""
LeetCode two pointers problems: container with most water, 3Sum, 3Sum
closest, two sum II, sort colors, squares of a sorted array, move zeroes,
remove element, valid word abbreviation

translated from go/dsa/two_pointers/two_pointers.go
"""


class Solution:
    """
    11. Container With Most Water

    Choose two lines that, with the x-axis, hold the most water:
    min(height[i], height[j]) * (j - i).

       Always move the shorter side

    Start with the widest pair. Moving the taller side shrinks the width
    and can't raise the shorter line, so it never helps; moving the shorter
    side is the only move that might.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def maxArea(self, height: list[int]) -> int:
        area = 0
        left, right = 0, len(height) - 1
        while left < right:
            area = max(area, min(height[left], height[right]) * (right - left))
            if height[left] > height[right]:
                right -= 1
            else:
                left += 1
        return area

    """
    15. 3Sum
    Given an array nums of n integers, are there elements a, b, c in nums
    such that a + b + c = 0?
    Find all unique triplets in the array which gives the sum of zero.

    Sort, then fix each first element and find pairs for the rest with two
    pointers moving inward. Skipping a value equal to the one before it,
    for the first element and after each find, keeps the triplets unique.

    Time: O(n²)
    Space: O(n) for the sorted copy, besides the output
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def threeSum(self, nums: list[int]) -> list[list[int]]:
        nums = sorted(nums)
        res = []
        for i in range(len(nums)):
            if i > 0 and nums[i] == nums[i - 1]:  # skip previously used num
                continue
            left, right = i + 1, len(nums) - 1
            while left < right:
                total = nums[i] + nums[left] + nums[right]
                if total == 0:
                    res.append([nums[i], nums[left], nums[right]])
                    left, right = left + 1, right - 1
                    while left < right and nums[left] == nums[left - 1]:
                        left += 1
                    while left < right and nums[right] == nums[right + 1]:
                        right -= 1
                elif total > 0:
                    right -= 1
                else:
                    left += 1
        return res

    """
    16. 3Sum Closest

    Return the sum of three integers in nums that is closest to target
    (LeetCode guarantees exactly one closest sum).

    As in 15: sort, fix the first element, and move two pointers inward
    toward target, since a sum below target needs a bigger left value and
    one above it a smaller right value. Keep the sum nearest target; an
    exact hit ends the search.

    Time: O(n²)
    Space: O(n) for the sorted copy
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def threeSumClosest(self, nums: list[int], target: int) -> int:
        nums = sorted(nums)
        best = nums[0] + nums[1] + nums[2]
        for i in range(len(nums)):
            if i > 0 and nums[i] == nums[i - 1]:
                continue
            left, right = i + 1, len(nums) - 1
            while left < right:
                total = nums[i] + nums[left] + nums[right]
                if total == target:
                    return target
                if abs(target - total) < abs(target - best):
                    best = total
                if total < target:
                    left += 1
                else:
                    right -= 1
        return best

    """
    167. Two Sum II - Input Array Is Sorted

    numbers is sorted ascending; return the 1-based indices of the one
    pair that sums to target.

    Pointers at both ends: a sum too small can only grow by moving left
    up, and a sum too big can only shrink by moving right down, so the
    search never steps past the pair.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def twoSum(self, numbers: list[int], target: int) -> list[int]:
        left, right = 0, len(numbers) - 1
        while left < right:
            total = numbers[left] + numbers[right]
            if total < target:
                left += 1
            elif total == target:
                return [left + 1, right + 1]
            else:
                right -= 1
        return []  # LeetCode guarantees a pair

    """
    75. Sort Colors

    Given an array nums with n objects colored red, white, or blue,
    sort them in-place so that objects of the same color are adjacent,
    with the colors in the order red, white, and blue.
                                 0,   1,         2

    [0, red)    → all 0s  (sorted)
    [red, i)    → all 1s  (sorted)
    [i, blue]   → unknown (unprocessed)
    (blue, n-1] → all 2s  (sorted)

    One pass (the Dutch national flag): a 0 swaps down to red, a 2 swaps
    up to blue, a 1 stays. After a swap with blue, i doesn't advance: the
    number swapped in hasn't been looked at yet.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def sortColors(self, nums: list[int]) -> None:
        red, blue, i = 0, len(nums) - 1, 0
        while i <= blue:
            if nums[i] == 0:  # red
                nums[i], nums[red] = nums[red], nums[i]
                red, i = red + 1, i + 1  # advance both of the pointers
            elif nums[i] == 2:  # blue
                nums[i], nums[blue] = nums[blue], nums[i]
                blue -= 1
            else:  # white
                i += 1

    """
    977. Squares of a Sorted Array

    nums is sorted ascending; return the squares of its numbers, sorted
    ascending.

    The largest square is at one of the two ends, the most negative number
    or the most positive. Compare the ends' squares and fill the result
    from the back.

    Time: O(n)
    Space: O(1) besides the output
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def sortedSquares(self, nums: list[int]) -> list[int]:
        res = [0] * len(nums)
        left, right = 0, len(nums) - 1
        for i in range(len(nums) - 1, -1, -1):
            left_sq, right_sq = nums[left] * nums[left], nums[right] * nums[right]
            if left_sq > right_sq:
                res[i] = left_sq
                left += 1
            else:
                res[i] = right_sq
                right -= 1
        return res

    """
    283. Move Zeroes

    Move every 0 to the end in place, keeping the other numbers' order.

    right visits every number and swaps each non-zero down to left, the
    next slot for a non-zero, so [0, left) holds the non-zeros in order and
    [left, right) only zeros.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def moveZeroes(self, nums: list[int]) -> None:
        left = 0
        for right in range(len(nums)):
            if nums[right] != 0:
                nums[left], nums[right] = nums[right], nums[left]
                left += 1

    """
    27. Remove Element

    Remove every val from nums in place and return k, the number left; the
    first k elements must be the kept ones, in any order.

    Copy each element that isn't val down to write_pos, the next free slot.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def removeElement(self, nums: list[int], val: int) -> int:
        write_pos = 0
        for num in nums:
            if num != val:
                nums[write_pos] = num
                write_pos += 1
        return write_pos

    """
    408. Valid Word Abbreviation

    For example, "substitution" could be abbreviated as:

    "s10n" → s + ubstitutio + n
    "sub4u4" → sub + stit + u + tion

    Walk abbr: digits build a count of letters to skip (a leading 0 is
    invalid), and a letter first applies the pending skip, then must match
    word at that position. Whatever skip is left must end exactly at the
    end of word.

    Time O(n) — single pass over abbr
    Space O(1)
    translated from go/dsa/two_pointers/two_pointers.go
    """

    def validWordAbbreviation(self, word: str, abbr: str) -> bool:
        word_ptr, num = 0, 0
        for ch in abbr:
            if ch.isdigit():
                if num == 0 and ch == "0":
                    return False  # leading zero
                num = num * 10 + int(ch)
            else:
                word_ptr += num
                num = 0
                if word_ptr >= len(word) or word[word_ptr] != ch:
                    return False
                word_ptr += 1
        return word_ptr + num == len(word)
