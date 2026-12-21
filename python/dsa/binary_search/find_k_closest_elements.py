class Solution:
    """
    658. Find K Closest Elements

    Given a sorted array, return the k elements closest to x, in ascending order.
    a is closer than b if |a - x| < |b - x|, or on a tie if a < b.

    Binary search on where the window starts, 0..n-k: the answer is k adjacent
    elements. Compare the two elements that window mid and window mid+1 don't
    share, arr[mid] and arr[mid+k]:
        arr[mid] farther from x  -> no answer starts at or before mid
        otherwise, or on a tie   -> arr[mid] is at least as good, so keep mid

        arr = [1,2,3,4,5], k = 4, x = 3
        lo=0 hi=1, mid=0: 3-1 > 5-3 is false (a tie) -> hi=0, answer [1,2,3,4]

    The distances stay signed. With absolute values, equal elements such as
    [1,1,2,2,2,2,2,3,3], k = 3, x = 3 compare 1 with 1 and stop too far left.

    Time: O(log(n - k) + k), the k for the slice
    Space: O(1) besides the result
    """
    def findClosestElements(self, arr: list[int], k: int, x: int) -> list[int]:
        lo, hi = 0, len(arr) - k
        while lo < hi:
            mid = (lo + hi) // 2
            if x - arr[mid] > arr[mid + k] - x:
                lo = mid + 1
            else:
                hi = mid
        return arr[lo:lo + k]
