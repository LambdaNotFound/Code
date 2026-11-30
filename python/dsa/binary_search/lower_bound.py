from bisect import bisect_left, bisect_right


class Solution:
    """
    229. Majority Element II (variant: the array is sorted)

    Find all elements in a sorted array appearing more than n/3 times.
    This does not solve 229 itself, whose array is not sorted.

    Follow-up: solve in better than O(n) time.

    At most 2 elements can appear more than n/3 times (pigeonhole). Each one
    fills a run longer than n/3, so it must cover index n/3 or 2n/3. The set
    keeps one candidate when both indexes land on the same value.

    Time: O(log n) Space: O(1)
    translated from go/dsa/binary_search/lower_bound.go
    """

    def majorityElements(self, arr: list[int]) -> list[int]:
        n = len(arr)
        candidates = {arr[n // 3], arr[2 * n // 3]}
        return [
            val
            for val in sorted(candidates)
            if bisect_right(arr, val) - bisect_left(arr, val) > n // 3
        ]
