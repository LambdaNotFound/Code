"""
Unit tests for greedy.py — LeetCode 55, 45, 134, 1024 and 621
"""

import copy
import itertools
import random
from collections import Counter, deque
from functools import cache

import pytest

from dsa.greedy.greedy import Solution


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_canJump in go/dsa/greedy/greedy_test.go
    ([2, 3, 1, 1, 4], True),
    ([3, 2, 1, 0, 4], False),
    ([0],             True),
    ([0, 1],          False),
    ([5, 0, 0, 0, 0], True),
    ([1, 0, 2],       False),
    ([1, 1, 1, 1],    True),
    ([2, 0, 1, 0, 1], False),
])
def test_can_jump(nums, want):
    assert Solution().canJump(nums) is want


@pytest.mark.parametrize("nums, want", [
    # same cases as Test_jump in go/dsa/greedy/greedy_test.go
    ([2, 3, 1, 1, 4], 2),
    ([2, 3, 0, 1, 4], 2),
    ([0],             0),
    ([5],             0),
    ([1, 1, 1, 1],    3),
    ([1, 2, 1, 1, 1], 3),
])
def test_jump(nums, want):
    assert Solution().jump(nums) == want


def jumps_bfs(nums: list[int]) -> list[int]:
    """The fewest jumps from index 0 to each index, by BFS, or -1 where none reaches."""
    dist = [-1] * len(nums)
    dist[0] = 0
    queue = deque([0])
    while queue:
        i = queue.popleft()
        for j in range(i + 1, min(i + nums[i], len(nums) - 1) + 1):
            if dist[j] == -1:
                dist[j] = dist[i] + 1
                queue.append(j)
    return dist


def test_jump_game_matches_bfs():
    rng = random.Random(45)
    for _ in range(300):
        nums = [rng.randint(0, 3) for _ in range(rng.randint(1, 15))]
        last = jumps_bfs(nums)[-1]
        assert Solution().canJump(nums) is (last != -1), nums
        if last != -1:
            assert Solution().jump(nums) == last, nums


@pytest.mark.parametrize("method", ["canCompleteCircuit", "canCompleteCircuitNaive"])
@pytest.mark.parametrize("gas, cost, want", [
    # same cases as Test_canCompleteCircuit in go/dsa/greedy/greedy_test.go
    ([1, 2, 3, 4, 5], [3, 4, 5, 1, 2], 3),
    ([2, 3, 4],       [3, 4, 3],       -1),
    ([5],             [4],             0),
    ([2, 2, 2],       [2, 2, 2],       0),
    ([1, 1, 1],       [2, 2, 2],       -1),
    ([3, 1, 1],       [1, 2, 2],       0),
])
def test_can_complete_circuit(method, gas, cost, want):
    assert getattr(Solution(), method)(gas, cost) == want


def gets_round(gas: list[int], cost: list[int], start: int) -> bool:
    tank = 0
    for k in range(len(gas)):
        i = (start + k) % len(gas)
        tank += gas[i] - cost[i]
        if tank < 0:
            return False
    return True


def test_can_complete_circuit_matches_naive():
    rng = random.Random(134)
    for _ in range(300):
        n = rng.randint(1, 8)
        gas = [rng.randint(0, 4) for _ in range(n)]
        cost = [rng.randint(0, 4) for _ in range(n)]
        got = Solution().canCompleteCircuit(gas, cost)
        if Solution().canCompleteCircuitNaive(gas, cost) == -1:
            assert got == -1, (gas, cost)
        else:
            # LeetCode promises a unique start; random inputs can have several
            assert gets_round(gas, cost, got), (gas, cost, got)


VIDEO_CASES = [
    # same cases as Test_videoStitching in go/dsa/greedy/greedy_test.go
    ([[0, 2], [4, 6], [8, 10], [1, 9], [1, 5], [5, 9]], 10, 3),
    ([[0, 1], [1, 2]],                                  5,  -1),
    ([[0, 10]],                                         10, 1),
    ([[0, 5], [5, 10]],                                 10, 2),
    ([[0, 3], [5, 10]],                                 10, -1),
    ([[1, 5], [5, 10]],                                 10, -1),
    ([],                                                5,  -1),
    ([[0, 5]],                                          0,  0),
    ([[0, 5], [0, 5], [0, 10]],                         10, 1),
    ([[5, 9], [1, 5], [0, 2], [1, 9]],                  9,  2),
]


@pytest.mark.parametrize("method", ["videoStitching", "videoStitchingJumpGame"])
@pytest.mark.parametrize("clips, time, want", VIDEO_CASES)
def test_video_stitching(method, clips, time, want):
    assert getattr(Solution(), method)(copy.deepcopy(clips), time) == want


@pytest.mark.parametrize("clips, time_range, want", [
    # same cases as Test_videoStitchingWithinRange in go/dsa/greedy/greedy_test.go
    ([[0, 2], [4, 6], [8, 10], [1, 9], [1, 5], [5, 9]], [0, 10], 3),
    ([[0, 4], [2, 6], [5, 9]],                          [2, 8],  2),
    ([[0, 5], [3, 9]],                                  [2, 9],  2),
    ([[4, 8]],                                          [2, 8],  -1),
    ([[3, 7]],                                          [3, 7],  1),
    ([[2, 15]],                                         [2, 10], 1),
    ([[3, 6], [5, 9]],                                  [3, 9],  2),
    ([[0, 4], [6, 10]],                                 [0, 10], -1),
    ([],                                                [0, 5],  -1),
    ([[3, 7]],                                          [5, 5],  0),
    ([[5, 9], [1, 5], [0, 2], [1, 9]],                  [0, 9],  2),
])
def test_video_stitching_within_range(clips, time_range, want):
    assert Solution().videoStitchingWithinRange(clips, time_range) == want


def fewest_clips(clips: list[list[int]], start: int, end: int) -> int:
    """Try every set of clips; the smallest that covers [start, end], or -1."""
    for size in range(1, len(clips) + 1):
        for chosen in itertools.combinations(sorted(clips), size):
            reach = start
            for lo, hi in chosen:
                if lo <= reach:
                    reach = max(reach, hi)
            if reach >= end:
                return size
    return -1


def test_video_stitching_matches_brute_force():
    rng = random.Random(1024)
    for _ in range(300):
        clips = []
        for _ in range(rng.randint(1, 8)):
            start = rng.randint(0, 9)
            clips.append([start, start + rng.randint(1, 5)])
        time = rng.randint(1, 10)
        want = fewest_clips(clips, 0, time)
        assert Solution().videoStitching(copy.deepcopy(clips), time) == want, (clips, time)
        assert Solution().videoStitchingJumpGame(copy.deepcopy(clips), time) == want, (clips, time)
        lo = rng.randint(0, 4)
        hi = lo + rng.randint(1, 6)
        assert Solution().videoStitchingWithinRange(clips, [lo, hi]) == fewest_clips(clips, lo, hi), (clips, lo, hi)


@pytest.mark.parametrize("tasks, n, want", [
    # same cases as Test_leastInterval in go/dsa/greedy/greedy_test.go
    ("AAABBB",    2, 8),
    ("ACABDB",    1, 6),
    ("AAABBB",    3, 10),
    ("A",         5, 1),
    ("ABCABC",    2, 6),
    ("AAABBBCCC", 2, 9),
])
def test_least_interval(tasks, n, want):
    assert Solution().leastInterval(list(tasks), n) == want


def fewest_intervals(tasks: str, n: int) -> int:
    """Search every choice at every interval: a task off cooldown, or idling."""
    labels = sorted(Counter(tasks))

    @cache
    def search(left: tuple[int, ...], wait: tuple[int, ...]) -> int:
        if not any(left):
            return 0
        ticked = tuple(max(0, w - 1) for w in wait)
        options = []
        if any(wait):  # idling with nothing cooling down would return to this state
            options.append(search(left, ticked))
        for i in range(len(labels)):
            if left[i] and not wait[i]:
                options.append(search(left[:i] + (left[i] - 1,) + left[i + 1:],
                                      ticked[:i] + (n,) + ticked[i + 1:]))
        return 1 + min(options)

    counts = Counter(tasks)
    return search(tuple(counts[label] for label in labels), (0,) * len(labels))


def test_least_interval_matches_search():
    rng = random.Random(621)
    for _ in range(200):
        tasks = "".join(rng.choice("ABC") for _ in range(rng.randint(1, 7)))
        n = rng.randint(0, 3)
        assert Solution().leastInterval(list(tasks), n) == fewest_intervals(tasks, n), (tasks, n)


def test_greedy_largest_inputs():
    # 55 and 45: LeetCode's 10⁴ elements
    ones = [1] * 10_000
    assert Solution().canJump(ones)
    assert Solution().jump(ones) == 9_999
    ones[5_000] = 0
    assert not Solution().canJump(ones)

    # 134: 10⁵ stations, each a loss of 1 but the last, which gains enough for all
    n = 100_000
    gas, cost = [1] * n, [2] * n
    gas[-1] = n + 1
    assert Solution().canCompleteCircuit(gas, cost) == n - 1

    # 621: 10⁴ copies of one task with cooldown 100, and every letter evenly
    assert Solution().leastInterval(["A"] * 10_000, 100) == 10_000 + 9_999 * 100
    mixed = list("ABCDEFGHIJKLMNOPQRSTUVWXYZ" * 384)
    assert Solution().leastInterval(mixed, 25) == len(mixed)
