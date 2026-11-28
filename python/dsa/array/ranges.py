from itertools import pairwise


class Solution:
    """
    Ranges template: one pass over each pair of neighbours (a, b)
        b == a + 1 → consecutive: the current range continues (228 Summary Ranges)
        b >  a + 1 → gap: [a + 1, b - 1] is missing (163 Missing Ranges)
    translated from go/dsa/array/ranges.go
    """

    def linearScan(self, nums: list[int]) -> list[list[int]]:
        return [[a + 1, b - 1] for a, b in pairwise(nums) if b > a + 1]

    """
    228. Summary Ranges

    Input: nums = [0,2,3,4,6,8,9]
    Output: ["0","2->4","6","8->9"]

    Time: O(n), Space: O(1) beyond the output
    translated from go/dsa/array/ranges.go
    """

    def summaryRangesClaude(self, nums: list[int]) -> list[str]:
        ranges = []
        i = 0
        while i < len(nums):
            start = i
            # extend the run while the next number is one more
            while i + 1 < len(nums) and nums[i + 1] == nums[i] + 1:
                i += 1
            ranges.append(str(nums[i]) if start == i else f"{nums[start]}->{nums[i]}")
            i += 1
        return ranges

    # Single loop alternative: close the run at i when i is the last index or
    # the next number breaks the sequence, then start the next run at i + 1.
    def summaryRanges(self, nums: list[int]) -> list[str]:
        ranges = []
        start = 0
        for i, num in enumerate(nums):
            if i + 1 == len(nums) or nums[i + 1] != num + 1:
                ranges.append(str(num) if start == i else f"{nums[start]}->{num}")
                start = i + 1
        return ranges

    """
    163. Missing Ranges

    Input:  nums=[0,1,3,50,75], lower=0, upper=99
    Output: [[2,2], [4,49], [51,74], [76,99]]

    Sentinels lower - 1 and upper + 1 turn the two ends into ordinary gaps.
    Time: O(n), Space: O(n)
    translated from go/dsa/array/ranges.go
    """

    def findMissingRanges(self, nums: list[int], lower: int, upper: int) -> list[list[int]]:
        bounds = [lower - 1, *nums, upper + 1]
        return [[a + 1, b - 1] for a, b in pairwise(bounds) if b - a >= 2]
