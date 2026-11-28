import copy

import pytest

from dsa.array.interval import Solution


@pytest.mark.parametrize(
    "intervals,expected",
    [
        ([[1, 3], [2, 6], [8, 10], [15, 18]], [[1, 6], [8, 10], [15, 18]]),
        ([[1, 4], [4, 5]], [[1, 5]]),
        ([[1, 2], [3, 4], [5, 6]], [[1, 2], [3, 4], [5, 6]]),
        ([[1, 5]], [[1, 5]]),
        ([[2, 6], [1, 3]], [[1, 6]]),
        ([[1, 10], [2, 5], [3, 7]], [[1, 10]]),
    ],
)
def test_merge(intervals, expected):
    assert Solution().merge(intervals) == expected


@pytest.mark.parametrize(
    "intervals,newInterval,expected",
    [
        ([[1, 3], [6, 9]], [2, 5], [[1, 5], [6, 9]]),
        (
            [[1, 2], [3, 5], [6, 7], [8, 10], [12, 16]],
            [4, 8],
            [[1, 2], [3, 10], [12, 16]],
        ),
        ([], [5, 7], [[5, 7]]),
        ([[1, 5]], [6, 8], [[1, 5], [6, 8]]),
        ([[3, 5]], [1, 2], [[1, 2], [3, 5]]),
        ([[1, 5]], [2, 3], [[1, 5]]),
        ([[1, 2], [3, 4]], [0, 10], [[0, 10]]),
    ],
)
def test_insert(intervals, newInterval, expected):
    assert Solution().insert(intervals, newInterval) == expected


@pytest.mark.parametrize(
    "intervals,expected",
    [
        ([[1, 2], [2, 3], [3, 4], [1, 3]], 1),
        ([[1, 2], [1, 2], [1, 2]], 2),
        ([[1, 2], [2, 3]], 0),
        ([[1, 100], [11, 22], [1, 11], [2, 12]], 2),
        ([[0, 1]], 0),
    ],
)
@pytest.mark.parametrize("method", ["eraseOverlapIntervals", "eraseOverlapIntervalsSortByEndTime"])
def test_eraseOverlapIntervals(method, intervals, expected):
    intervals = copy.deepcopy(intervals)  # both methods sort in place
    assert getattr(Solution(), method)(intervals) == expected


@pytest.mark.parametrize(
    "firstList,secondList,expected",
    [
        (
            [[0, 2], [5, 10], [13, 23], [24, 25]],
            [[1, 5], [8, 12], [15, 24], [25, 26]],
            [[1, 2], [5, 5], [8, 10], [15, 23], [24, 24], [25, 25]],
        ),
        ([[1, 3], [5, 9]], [], []),
        ([], [[4, 8], [10, 12]], []),
        ([[1, 7]], [[3, 10]], [[3, 7]]),
        ([[1, 4], [6, 8]], [[2, 3], [5, 7]], [[2, 3], [6, 7]]),
    ],
)
def test_intervalIntersection(firstList, secondList, expected):
    assert Solution().intervalIntersection(firstList, secondList) == expected


@pytest.mark.parametrize(
    "intervals,expected",
    [
        # same cases as Test_canAttendMeetings in go/dsa/array/interval_test.go
        ([[0, 30], [35, 50], [55, 60]], True),
        ([[0, 30], [5, 10]], False),
        ([[0, 10], [10, 20]], True),
        ([[5, 10]], True),
        ([[1, 5], [1, 5]], False),
        ([], True),
        # unsorted input, overlap only visible after sorting
        ([[15, 20], [0, 30]], False),
    ],
)
def test_canAttendMeetings(intervals, expected):
    assert Solution().canAttendMeetings(copy.deepcopy(intervals)) == expected


MEETING_ROOMS_METHODS = ["minMeetingRooms", "minMeetingRoomsSweepLine", "minMeetingRoomsMinHeap"]


@pytest.mark.parametrize("method", MEETING_ROOMS_METHODS)
@pytest.mark.parametrize(
    "intervals,expected",
    [
        # same cases as Test_minMeetingRooms in go/dsa/array/interval_test.go
        ([[0, 30], [5, 10], [15, 20]], 2),
        ([[0, 10], [10, 20]], 1),
        ([[0, 10], [1, 9], [2, 8]], 3),
        ([[5, 10]], 1),
        ([[0, 5], [0, 5]], 2),
        ([], 0),
        # LeetCode example 2
        ([[7, 10], [2, 4]], 1),
    ],
)
def test_minMeetingRooms(method, intervals, expected):
    assert getattr(Solution(), method)(copy.deepcopy(intervals)) == expected


@pytest.mark.parametrize("method", ["carPooling", "carPoolingDifferenceArray"])
@pytest.mark.parametrize(
    "trips,capacity,expected",
    [
        # same cases as Test_carPooling in go/dsa/array/interval_test.go
        ([[3, 1, 5]], 3, True),
        ([[3, 1, 5], [3, 3, 7]], 4, False),
        ([[2, 1, 5], [3, 5, 7]], 3, True),  # alight before board at stop 5
        ([[2, 1, 5], [3, 3, 7]], 4, False),
        ([[1, 0, 100]], 100, True),
        # LeetCode example 2, and the far end of the stop range
        ([[2, 1, 5], [3, 3, 7]], 5, True),
        ([[5, 999, 1000]], 4, False),
    ],
)
def test_carPooling(method, trips, capacity, expected):
    assert getattr(Solution(), method)(trips, capacity) == expected


@pytest.mark.parametrize("method", ["employeeFreeTime", "employeeFreeTimeHeap"])
@pytest.mark.parametrize(
    "schedule,expected",
    [
        # same cases as Test_employeeFreeTime in go/dsa/array/interval_test.go
        ([[[1, 3], [6, 7]], [[2, 4]], [[2, 5], [9, 12]]], [[5, 6], [7, 9]]),
        ([[[1, 3]], [[5, 7]]], [[3, 5]]),
        ([[[1, 5]], [[2, 4]]], []),
        ([[[1, 2]], [[4, 5]], [[7, 8]]], [[2, 4], [5, 7]]),
        # docstring example; touching intervals leave no zero-length gap
        ([[[2, 4], [7, 10]], [[1, 5]], [[6, 9]]], [[5, 6]]),
        ([[[1, 3]], [[3, 5]]], []),
    ],
)
def test_employeeFreeTime(method, schedule, expected):
    original = copy.deepcopy(schedule)
    assert getattr(Solution(), method)(schedule) == expected
    assert schedule == original  # neither version modifies the input


@pytest.mark.parametrize(
    "slots1,slots2,duration,expected",
    [
        # same cases as Test_minAvailableDuration in go/dsa/array/interval_test.go
        ([[10, 50], [60, 120], [140, 210]], [[0, 15], [60, 70]], 8, [60, 68]),
        ([[10, 50], [60, 120], [140, 210]], [[0, 15], [60, 70]], 12, []),
        ([[10, 20]], [[15, 30]], 5, [15, 20]),
        ([[140, 210], [10, 50], [60, 120]], [[60, 70], [0, 15]], 8, [60, 68]),
        ([[0, 100]], [[50, 60], [10, 30]], 5, [10, 15]),
        ([[0, 10]], [[10, 20]], 1, []),
    ],
)
def test_minAvailableDuration(slots1, slots2, duration, expected):
    assert Solution().minAvailableDuration(slots1, slots2, duration) == expected
