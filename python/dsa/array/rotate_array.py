class Solution:
    """
    189. Rotate Array

    [1,2,3,4,5,6,7], k = 3 => [5,6,7,1,2,3,4]

    reverse subarray + full reverse
    [0:n-k] [n-k,n]
    4,3,2,1, 7,6,5  → reverse all → 5,6,7,1,2,3,4
    Time: O(n), Space: O(1)
    translated from go/dsa/array/rotate_array.go
    """

    def rotate(self, nums: list[int], k: int) -> None:
        n = len(nums)
        k %= n

        def reverse(lo: int, hi: int) -> None:
            """Reverse nums[lo:hi] in place."""
            hi -= 1
            while lo < hi:
                nums[lo], nums[hi] = nums[hi], nums[lo]
                lo, hi = lo + 1, hi - 1

        reverse(0, n - k)
        reverse(n - k, n)
        nums.reverse()

    # Slicing alternative, the Pythonic one-liner: build the rotated list and
    # assign it back through nums[:] so the caller's list changes. O(n) extra
    # space for the new list. k == 0 still works: nums[-0:] is all of nums and
    # nums[:-0] is empty.
    def rotateSlicing(self, nums: list[int], k: int) -> None:
        k %= len(nums)
        nums[:] = nums[-k:] + nums[:-k]
