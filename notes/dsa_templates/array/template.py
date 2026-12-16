"""Array templates: interval merge, interval intersection, sweep line for
peak overlap, cyclic sort, and rotation by reversal.

Lines marked SLOT change from problem to problem.
"""


def merge(intervals: list[list[int]]) -> list[list[int]]:
    """Merge overlapping [start, end] intervals. 56, 57; 435 counts drops.

    >>> merge([[8, 10], [1, 3], [2, 6], [15, 18]])
    [[1, 6], [8, 10], [15, 18]]
    """
    merged: list[list[int]] = []
    for start, end in sorted(intervals):
        if merged and start <= merged[-1][1]:  # SLOT: overlap test
            merged[-1][1] = max(merged[-1][1], end)
        else:
            merged.append([start, end])
    return merged


def intersect(a: list[list[int]], b: list[list[int]]) -> list[list[int]]:
    """Intersections of two sorted lists of disjoint closed intervals. 986, 1229.

    The overlap is [max(starts), min(ends)]; advance whichever ends first.

    >>> intersect([[0, 2], [5, 10], [13, 23], [24, 25]],
    ...           [[1, 5], [8, 12], [15, 24], [25, 26]])
    [[1, 2], [5, 5], [8, 10], [15, 23], [24, 24], [25, 25]]
    """
    res: list[list[int]] = []
    i = j = 0
    while i < len(a) and j < len(b):
        lo, hi = max(a[i][0], b[j][0]), min(a[i][1], b[j][1])
        if lo <= hi:  # SLOT: what to do with an overlap
            res.append([lo, hi])
        if a[i][1] < b[j][1]:
            i += 1
        else:
            j += 1
    return res


def max_overlap(intervals: list[list[int]]) -> int:
    """Most half-open [start, end) intervals open at once. 253, 1094, 759.

    Sweep line: +1 at a start, -1 at an end; (pos, -1) sorts before
    (pos, +1), so an interval ending at t frees its slot for one starting at t.

    >>> max_overlap([[0, 30], [5, 10], [15, 20]]), max_overlap([[1, 5], [5, 10]])
    (2, 1)
    """
    events = sorted(
        [(start, 1) for start, _ in intervals] + [(end, -1) for _, end in intervals]
    )  # SLOT: the deltas
    best = open_now = 0
    for _, delta in events:
        open_now += delta
        best = max(best, open_now)
    return best


def first_missing_positive(nums: list[int]) -> int:
    """Smallest positive int absent from nums, O(n) time, O(1) space. 41.

    Cyclic sort: put each v in [1, n] at index v - 1, then scan.

    >>> first_missing_positive([3, 4, -1, 1]), first_missing_positive([1, 2, 0])
    (2, 3)
    """
    n = len(nums)
    for i in range(n):
        while 1 <= nums[i] <= n and nums[nums[i] - 1] != nums[i]:  # SLOT: has a home?
            j = nums[i] - 1
            nums[i], nums[j] = nums[j], nums[i]  # index j first: it reads nums[i]
    for i, v in enumerate(nums):
        if v != i + 1:
            return i + 1
    return n + 1


def rotate(nums: list[int], k: int) -> None:
    """Rotate right by k in place with three reversals. 189, 151.

    >>> nums = [1, 2, 3, 4, 5, 6, 7]
    >>> rotate(nums, 3)
    >>> nums
    [5, 6, 7, 1, 2, 3, 4]
    """
    if not nums:
        return
    k %= len(nums)
    nums.reverse()
    nums[:k] = nums[:k][::-1]
    nums[k:] = nums[k:][::-1]
