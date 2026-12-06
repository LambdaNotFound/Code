"""
LeetCode counting problems: majority vote

translated from go/dsa/counting/majority_vote.go
"""


class Solution:
    """
    169. Majority Element

    The majority element appears more than ⌊n / 2⌋ times, and LeetCode
    guarantees there is one.

    Boyer-Moore Majority Vote Algorithm: each element votes for the current
    candidate or against it. The majority element has more votes than all
    the others together, so it is the candidate left standing.

    Time: O(n) Space: O(1)
    translated from go/dsa/counting/majority_vote.go
    """

    def majorityElement(self, nums: list[int]) -> int:
        candidate, votes = nums[0], 1
        for num in nums[1:]:
            if votes == 0:
                candidate, votes = num, 1
            elif num == candidate:
                votes += 1
            else:
                votes -= 1
        return candidate
