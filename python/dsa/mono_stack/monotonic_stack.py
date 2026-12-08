"""
LeetCode monotonic stack problems: trapping rain water, largest rectangle in
a histogram, daily temperatures, remove duplicate letters

Monotonic stack template:

    for item in items:
        while stack and stack[-1] <> item:
            stack.pop()
            processing
        stack.append(item)

translated from go/dsa/mono_stack/monotonic_stack.go
"""

from collections import defaultdict
from itertools import chain


class Solution:
    """
    42. Trapping Rain Water <- Monotonic Descending Stack

    Keep a stack of indices whose heights decrease from bottom to top. A bar
    taller than the top pops it: the popped bar is the bottom of a pool whose
    walls are the new top (left) and the current bar (right), so the pool adds
    (min(left, right) - bottom) × (the gap between the walls). With no left
    wall left, nothing is trapped.

    Time: O(n), each index pushed and popped once
    Space: O(n) for the stack
    translated from go/dsa/mono_stack/monotonic_stack.go
    """

    def trap(self, height: list[int]) -> int:
        water = 0
        stack: list[int] = []  # indices, heights decreasing from bottom to top
        for i, right in enumerate(height):
            while stack and height[stack[-1]] < right:
                bottom = height[stack.pop()]
                if not stack:
                    break  # no left wall
                left = stack[-1]
                water += (min(height[left], right) - bottom) * (i - left - 1)
            stack.append(i)
        return water

    """
    84. Largest Rectangle in Histogram <- Monotonic Ascending Stack

    Keep a stack of indices whose heights increase from bottom to top. A lower
    bar pops every taller one: the popped bar's rectangle spans from just after
    the new top to just before the current bar, since everything in between is
    at least as tall. chain adds a last bar of height 0 that flushes the stack
    without copying or changing heights.

    Time: O(n), each index pushed and popped once
    Space: O(n) for the stack
    translated from go/dsa/mono_stack/monotonic_stack.go
    """

    def largestRectangleArea(self, heights: list[int]) -> int:
        best = 0
        stack: list[int] = []  # indices, heights increasing from bottom to top
        for i, h in enumerate(chain(heights, [0])):
            while stack and heights[stack[-1]] > h:
                height = heights[stack.pop()]
                width = i - stack[-1] - 1 if stack else i  # an empty stack reaches index 0
                best = max(best, height * width)
            stack.append(i)
        return best

    """
    739. Daily Temperatures

    days to wait until next *warmer* day
    Input: temperatures = [73,74,75,71,69,72,76,73]
    Output: [1,1,4,2,1,1,0,0]

    Keep a stack of the days still waiting, their temperatures non-increasing
    from bottom to top. A warmer day pops every cooler day on top and answers
    it; days left on the stack at the end keep their 0.

    Time: O(n), each day pushed and popped once
    Space: O(n) for the stack
    translated from go/dsa/mono_stack/monotonic_stack.go
    """

    def dailyTemperatures(self, temperatures: list[int]) -> list[int]:
        waits = [0] * len(temperatures)
        stack: list[int] = []  # days still waiting
        for i, temp in enumerate(temperatures):
            while stack and temperatures[stack[-1]] < temp:
                j = stack.pop()
                waits[j] = i - j
            stack.append(i)
        return waits

    # dailyTemperaturesRightToLeft walks from the last day back, keeping a
    # stack of the days ahead that can still be someone's next warmer day.
    # Before answering day i it pops every day no warmer than i, which i hides
    # from all the days before it; the top is then i's answer, and an empty
    # stack leaves the 0.
    # Time: O(n)
    # Space: O(n) for the stack
    def dailyTemperaturesRightToLeft(self, temperatures: list[int]) -> list[int]:
        waits = [0] * len(temperatures)
        stack: list[int] = []
        for i in reversed(range(len(temperatures))):
            while stack and temperatures[stack[-1]] <= temperatures[i]:
                stack.pop()
            if stack:
                waits[i] = stack[-1] - i
            stack.append(i)
        return waits

    """
    316. Remove Duplicate Letters

    Return the lexicographically smallest subsequence of s that holds each
    distinct letter exactly once.
    Input: s = "cbacdcbc"
    Output: "acdb"

    Build the answer on a stack, left to right, skipping letters already on
    it. Before pushing a letter, pop every larger letter on top that appears
    again later: taking its later copy instead puts the smaller letter first.
    A letter at its last occurrence stays, whatever comes after.

    Time: O(n)
    Space: O(1) besides the output: 26 letters at most on the stack
    translated from go/dsa/mono_stack/monotonic_stack.go
    """

    def removeDuplicateLetters(self, s: str) -> str:
        last_index: dict[str, int] = {}
        for i, ch in enumerate(s):
            last_index[ch] = i

        stack: list[str] = []
        in_stack: defaultdict[str, bool] = defaultdict(bool)
        for i, ch in enumerate(s):
            if in_stack[ch]:
                continue
            while stack and stack[-1] > ch and last_index[stack[-1]] > i:
                in_stack[stack[-1]] = False
                stack.pop()
            in_stack[ch] = True
            stack.append(ch)

        return ''.join(stack)
