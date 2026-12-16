"""Counting: Boyer–Moore majority vote, its n/3 generalization, and
bucketing values by frequency.

Lines marked SLOT change from problem to problem. collections.Counter does
the counting; Counter.most_common(k) is O(n log k) with a heap, which is
fine in practice. The bucket version below is O(n).
"""

from collections import Counter


def majority_element(nums: list[int]) -> int:
    """The value filling more than half of nums. Boyer–Moore. 169, 1150.

    >>> majority_element([2, 2, 1, 1, 1, 2, 2])
    2
    """
    candidate, count = 0, 0
    for v in nums:
        if count == 0:
            candidate = v
        count += 1 if v == candidate else -1
    return candidate


def majority_elements(nums: list[int]) -> list[int]:
    """Every value appearing more than n/3 times; two candidates. 229.

    >>> sorted(majority_elements([1, 1, 1, 3, 3, 2, 2, 2])), majority_elements([3, 2, 3])
    ([1, 2], [3])
    """
    c1, c2, n1, n2 = 0, 1, 0, 0  # distinct starting candidates
    for v in nums:
        if v == c1:
            n1 += 1
        elif v == c2:
            n2 += 1
        elif n1 == 0:
            c1, n1 = v, 1
        elif n2 == 0:
            c2, n2 = v, 1
        else:
            n1 -= 1
            n2 -= 1
    return [c for c in (c1, c2) if nums.count(c) > len(nums) // 3]  # SLOT: the threshold


def top_k_frequent(nums: list[int], k: int) -> list[int]:
    """The k most frequent values in O(n) with buckets by count. 347, 451, 692.

    >>> top_k_frequent([1, 1, 1, 2, 2, 3], 2)
    [1, 2]
    """
    freq = Counter(nums)  # SLOT: what to count
    buckets: list[list[int]] = [[] for _ in range(len(nums) + 1)]
    for v, c in freq.items():
        buckets[c].append(v)
    res: list[int] = []
    for bucket in reversed(buckets):
        res.extend(bucket)
        if len(res) >= k:
            break
    return res[:k]
