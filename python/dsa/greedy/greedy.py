"""
LeetCode greedy problems: jump game I and II, gas station, video stitching,
task scheduler

translated from go/dsa/greedy/greedy.go
"""

from collections import Counter


class Solution:
    """
    55. Jump Game

    Each element is the longest jump from its index; return whether the last
    index can be reached from the first.

    The reachable indices always form a prefix, so one number, the end of that
    prefix, stands for all of them: index i is reachable while i <= reach, and
    it stretches the prefix to i + nums[i]. dp/jump_game.py has the table
    version.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/greedy/greedy.go
    """

    def canJump(self, nums: list[int]) -> bool:
        reach = 0
        for i, num in enumerate(nums):
            if i > reach:
                return False
            reach = max(reach, i + num)
        return True

    """
    45. Jump Game II

    Return the fewest jumps to reach the last index; it is always reachable.

    BFS by levels without a queue: level_end ends the stretch of indices
    reachable with `jumps` jumps, and farthest the stretch reachable with one
    more. Reaching level_end finishes a level, so the next jump extends the
    reach to farthest. dp/jump_game.py has the O(n²) table version.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/greedy/greedy.go
    """

    def jump(self, nums: list[int]) -> int:
        jumps = level_end = farthest = 0
        for i in range(len(nums) - 1):
            farthest = max(farthest, i + nums[i])
            if i == level_end:  # this level is done: jump once more
                jumps, level_end = jumps + 1, farthest
                if level_end >= len(nums) - 1:
                    break
        return jumps

    """
    134. Gas Station
    Given two integer arrays gas and cost, return the starting gas station's index
    if you can travel around the circuit once in the clockwise direction,
    otherwise return -1

    If the total gas covers the total cost, some start works. Going round from
    start, if the tank goes negative at station i, no station from start to i
    can be the start either: each arrives at i with no more gas than start
    did, since start reached it with a tank of at least 0. So the next
    candidate is i + 1, and one pass finds the start.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/greedy/greedy.go
    """

    def canCompleteCircuit(self, gas: list[int], cost: list[int]) -> int:
        total = tank = start = 0
        for i, (g, c) in enumerate(zip(gas, cost)):
            total += g - c
            tank += g - c
            if tank < 0:  # can't reach i + 1 from start: start fresh there
                start, tank = i + 1, 0
        return start if total >= 0 else -1

    # canCompleteCircuitNaive: try every start and drive round until the tank
    # goes negative. For comparison: LeetCode's 10⁵ stations make it 10¹⁰ steps.
    # Time: O(n²)
    # Space: O(1)
    def canCompleteCircuitNaive(self, gas: list[int], cost: list[int]) -> int:
        n = len(gas)
        for start in range(n):
            tank = 0
            for k in range(n):
                i = (start + k) % n
                tank += gas[i] - cost[i]
                if tank < 0:
                    break  # can't continue from this start
            else:
                return start  # went all the way round
        return -1

    """
    1024. Video Stitching

    Return the minimum number of clips needed so that we can cut the clips into segments that cover the entire sporting event [0, time]. If the task is impossible, return -1.

    Sort the clips by start. Each round takes, among the clips that start by
    the end covered so far, the one that reaches farthest: 45's greedy, with
    clips as the jumps.

    Time: O(n log n) for the sort
    Space: O(n) for the sorted copy
    translated from go/dsa/greedy/greedy.go
    """

    def videoStitching(self, clips: list[list[int]], time: int) -> int:
        return self._cover(sorted(clips), 0, time)

    # videoStitchingWithinRange: a variant, not a LeetCode problem, that covers
    # [time_range[0], time_range[1]] instead of [0, time]. Clips that end before
    # the range starts never stretch the reach, so they drop out on their own.
    # Time: O(n log n) for the sort
    # Space: O(n) for the sorted copy
    def videoStitchingWithinRange(self, clips: list[list[int]], time_range: list[int]) -> int:
        return self._cover(sorted(clips), time_range[0], time_range[1])

    @staticmethod
    def _cover(clips: list[list[int]], start: int, end: int) -> int:
        """The fewest of the sorted clips that cover [start, end], or -1."""
        covered = farthest = start
        count = i = 0
        while covered < end:
            while i < len(clips) and clips[i][0] <= covered:  # clips that overlap what's covered
                farthest = max(farthest, clips[i][1])
                i += 1
            if farthest == covered:
                return -1  # a gap no clip spans
            count, covered = count + 1, farthest
        return count

    # videoStitchingJumpGame: 45's jump game without the sort. max_end[t] is
    # the farthest any clip starting at t reaches, the longest jump from t;
    # then jumps are counted across [0, time] level by level, as in 45.
    # Time: O(n + time)
    # Space: O(time)
    def videoStitchingJumpGame(self, clips: list[list[int]], time: int) -> int:
        max_end = [0] * (time + 1)
        for start, end in clips:
            if start <= time:
                max_end[start] = max(max_end[start], end)
        level_end = farthest = count = 0
        for t in range(time):
            farthest = max(farthest, max_end[t])
            if t == level_end:
                if farthest == level_end:
                    return -1
                count, level_end = count + 1, farthest
        return count

    """
    621. Task Scheduler

    Given CPU tasks as capital letters and a cooldown n, return the fewest
    intervals that run them all, but there's a constraint: there has to be a
    gap of at least n intervals between two tasks with the same label. The CPU
    may sit idle.

    The most frequent task sets a frame: max_freq - 1 parts of n + 1 slots,
    each opened by it, then a last run of the tasks that share the top
    frequency. The other tasks fill the idle slots; when they outnumber the
    slots, no slot needs to stay idle and the answer is len(tasks). Go counts
    the idle slots left over; the same count folds into one max:
    len(tasks) + max(0, idles) = max(len(tasks), frame).

    Time: O(len(tasks))
    Space: O(1), one count per letter
    translated from go/dsa/greedy/greedy.go
    """

    def leastInterval(self, tasks: list[str], n: int) -> int:
        counts = Counter(tasks).values()
        max_freq = max(counts)
        tied = sum(1 for count in counts if count == max_freq)
        return max(len(tasks), (max_freq - 1) * (n + 1) + tied)
