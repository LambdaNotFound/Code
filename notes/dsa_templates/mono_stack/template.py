"""Monotonic stack: indices whose values stay sorted, so when a new element
pops an index, the new element is that index's next greater (or smaller) and
the element below it is its previous one. Each index is pushed and popped
once: O(n).

A list is the stack. Lines marked SLOT change from problem to problem.
"""


def next_greater(nums: list[int]) -> list[int]:
    """Index of the next strictly greater element to the right, or -1. 739, 496, 503, 901.

    >>> temps = [73, 74, 75, 71, 69, 72, 76, 73]
    >>> nxt = next_greater(temps)
    >>> nxt
    [1, 2, 6, 5, 5, 6, -1, -1]
    >>> [j - i if j >= 0 else 0 for i, j in enumerate(nxt)]  # 739
    [1, 1, 4, 2, 1, 1, 0, 0]
    """
    nxt = [-1] * len(nums)
    stack: list[int] = []  # indices still waiting; values non-increasing
    for i, x in enumerate(nums):
        while stack and nums[stack[-1]] < x:  # SLOT: > for next smaller
            nxt[stack.pop()] = i
        stack.append(i)
    return nxt


def largest_rectangle(heights: list[int]) -> int:
    """Largest rectangle in a histogram; a 0 bar at the end flushes. 84, 85, 1793.

    >>> largest_rectangle([2, 1, 5, 6, 2, 3]), largest_rectangle([2, 4])
    (10, 4)
    """
    best = 0
    stack: list[int] = []  # indices; heights increasing
    for i, h in enumerate([*heights, 0]):
        while stack and heights[stack[-1]] >= h:
            top = stack.pop()
            left = stack[-1] if stack else -1
            best = max(best, heights[top] * (i - left - 1))  # SLOT: contribution
        stack.append(i)
    return best


def trap(height: list[int]) -> int:
    """Rain water between bars, filled one layer per pop. 42.

    >>> trap([0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), trap([4, 2, 0, 3, 2, 5])
    (6, 9)
    """
    water = 0
    stack: list[int] = []  # indices; heights decreasing
    for i, h in enumerate(height):
        while stack and height[stack[-1]] < h:
            bottom = height[stack.pop()]
            if not stack:
                break  # no left wall
            left = stack[-1]
            water += (min(height[left], h) - bottom) * (i - left - 1)
        stack.append(i)
    return water


def remove_duplicate_letters(s: str) -> str:
    """Smallest subsequence holding each letter once; greedy stack. 316, 1081, 402.

    >>> remove_duplicate_letters("bcabc"), remove_duplicate_letters("cbacdcbc")
    ('abc', 'acdb')
    """
    last = {c: i for i, c in enumerate(s)}
    stack: list[str] = []
    in_stack: set[str] = set()
    for i, c in enumerate(s):
        if c in in_stack:
            continue
        while stack and stack[-1] > c and last[stack[-1]] > i:  # SLOT: when to pop
            in_stack.remove(stack.pop())
        stack.append(c)
        in_stack.add(c)
    return "".join(stack)
