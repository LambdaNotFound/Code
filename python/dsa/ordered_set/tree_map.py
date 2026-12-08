"""
LeetCode ordered set problems: a sorted-key map, and longest subarray within
a limit on a sorted window

translated from go/dsa/ordered_set/tree_map.go
"""

from bisect import bisect_left, bisect_right, insort


class TreeMap:
    """
    A dict whose keys are also kept in a sorted list. bisect answers ceiling
    and floor queries, and Python's standard library has no ordered map
    (LeetCode's Python also offers sortedcontainers, which this repo doesn't
    install). floor and ceil return None where Go returns (0, false).

    put is O(n) for a new key, which shifts the list, and O(1) for an existing
    one; floor and ceil are O(log n).
    """

    def __init__(self) -> None:
        self.keys: list[int] = []  # sorted
        self.values: dict[int, int] = {}

    def put(self, key: int, value: int) -> None:
        if key not in self.values:
            insort(self.keys, key)  # shifts the keys after it right
        self.values[key] = value

    def floor(self, key: int) -> int | None:
        """The largest key <= key."""
        i = bisect_right(self.keys, key)
        return self.keys[i - 1] if i else None

    def ceil(self, key: int) -> int | None:
        """The smallest key >= key."""
        i = bisect_left(self.keys, key)
        return self.keys[i] if i < len(self.keys) else None


class Solution:
    """
    1438. Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit

    window = sorted map { value: frequency }

    for each right pointer:
       add nums[right] to window

       while window.max - window.min > limit:
           remove nums[left] from window
           left++

        ans = max(ans, right - left + 1)

    The sorted map is TreeMap's idea: distinct values in a sorted list, their
    counts in a dict, so the window's min and max are the list's ends. Finding
    a value is O(log d), but a value that enters or leaves the window shifts
    the list, O(d) for d distinct values in it. mono_queue/mono_queue.py
    solves this in O(n) with two monotonic queues.

    Time: O(n · d), O(n²) when the values are distinct and all fit the limit;
    a balanced tree would make it O(n log n)
    Space: O(d)
    translated from go/dsa/ordered_set/tree_map.go
    """

    def longestSubarray(self, nums: list[int], limit: int) -> int:
        keys: list[int] = []  # distinct values in the window, sorted
        freq: dict[int, int] = {}  # value -> count in the window
        left = best = 0
        for right, num in enumerate(nums):
            freq[num] = freq.get(num, 0) + 1
            if freq[num] == 1:  # new key
                insort(keys, num)

            while keys[-1] - keys[0] > limit:
                out = nums[left]
                freq[out] -= 1
                if freq[out] == 0:
                    del freq[out]
                    keys.pop(bisect_left(keys, out))
                left += 1

            best = max(best, right - left + 1)
        return best
