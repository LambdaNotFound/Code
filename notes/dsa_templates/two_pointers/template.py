"""Two pointers: opposite ends, fix one then pair, read/write compaction,
three-way partition, and a walk over two sequences.

Lines marked SLOT change from problem to problem.
"""


def pair_with_sum(nums: list[int], target: int) -> tuple[int, int] | None:
    """Indices i < j of a sorted list with nums[i] + nums[j] == target.

    Opposite ends: each step drops one index that can't be in any answer.
    11, 167, 977.

    >>> pair_with_sum([2, 7, 11, 15], 9)
    (0, 1)
    >>> pair_with_sum([1, 2], 7) is None
    True
    """
    left, right = 0, len(nums) - 1
    while left < right:
        total = nums[left] + nums[right]
        if total == target:  # SLOT: the condition that ends the search
            return left, right
        if total < target:  # SLOT: which side can't be in any answer
            left += 1
        else:
            right -= 1
    return None


def three_sum(nums: list[int]) -> list[list[int]]:
    """Every unique triplet summing to zero; sorts nums in place.

    Fix the first element, run opposite ends on the rest, skip equal
    neighbors. 15, 16; add one more fixed loop for 18.

    >>> three_sum([-1, 0, 1, 2, -1, -4])
    [[-1, -1, 2], [-1, 0, 1]]
    """
    nums.sort()
    res: list[list[int]] = []
    for i in range(len(nums) - 2):
        if i > 0 and nums[i] == nums[i - 1]:
            continue  # same first element, same triplets
        if nums[i] > 0:
            break  # SLOT: prune once no triplet can reach the target
        left, right = i + 1, len(nums) - 1
        while left < right:
            total = nums[i] + nums[left] + nums[right]
            if total < 0:
                left += 1
            elif total > 0:
                right -= 1
            else:
                res.append([nums[i], nums[left], nums[right]])
                while left < right and nums[left] == nums[left + 1]:
                    left += 1
                while left < right and nums[right] == nums[right - 1]:
                    right -= 1
                left += 1
                right -= 1
    return res


def remove_duplicates(nums: list[int], k: int) -> int:
    """Compact a sorted list in place so each value appears at most k times.

    Returns the new length; nums[:write] is the kept prefix.
    26 (k=1), 80 (k=2); 27 and 283 only change the keep test.

    >>> nums = [1, 1, 1, 2, 2, 3]
    >>> n = remove_duplicates(nums, 2)
    >>> nums[:n]
    [1, 1, 2, 2, 3]
    """
    write = 0
    for x in nums:
        if write < k or x != nums[write - k]:  # SLOT: keep x?
            nums[write] = x
            write += 1
    return write


def sort_colors(nums: list[int]) -> None:
    """Sort 0s, 1s and 2s in one pass (Dutch national flag). 75.

    Regions: [0, low) 0s, [low, mid) 1s, [mid, high] unseen, (high, end] 2s.

    >>> nums = [2, 0, 2, 1, 1, 0]
    >>> sort_colors(nums)
    >>> nums
    [0, 0, 1, 1, 2, 2]
    """
    low, mid, high = 0, 0, len(nums) - 1
    while mid <= high:
        if nums[mid] == 0:  # SLOT: classify as less, equal or greater
            nums[low], nums[mid] = nums[mid], nums[low]
            low += 1
            mid += 1
        elif nums[mid] == 1:
            mid += 1
        else:
            nums[mid], nums[high] = nums[high], nums[mid]
            high -= 1  # mid stays: the value swapped in is unseen


def is_subsequence(s: str, t: str) -> bool:
    """Whether s is a subsequence of t. 392, 408, 1570.

    >>> is_subsequence("abc", "ahbgdc"), is_subsequence("axc", "ahbgdc")
    (True, False)
    """
    i = 0
    for ch in t:
        if i < len(s) and s[i] == ch:  # SLOT: when the first pointer advances
            i += 1
    return i == len(s)
