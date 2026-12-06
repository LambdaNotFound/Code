package array

import (
	"container/heap"
	. "gocode/dsa/types"
	"sort"
)

/*
 * Intervals => sort intervals by start time, such that intervals[i].Start < intervals[j].Start
 *
 * 1. overlap: intervals[i].End >= intervals[j].Start
 *  i:        [a, ..., b]
 *  j:            [x, ..., y]               merge: End = max(intervals[i].End, intervals[j].End)
 *
 * 2. overlap: intervals[i].End >= intervals[j].Start && intervals[i].End >= intervals[j].End
 *  i:        [a, ............, b]
 *  j:            [x, ..., y]               merge: End = max(intervals[i].End, intervals[j].End)
 *
 * 3. no overlap: intervals[i].End < intervals[j].Start
 *  i:        [a, ..., b]
 *  j:                      [x, ..., y]
 *
 *
 * Two intervals [a,b] and [c,d] overlap iff: a <= d AND c <= b
 *
 * They DON'T overlap iff:
 *   b < c  (first ends before second starts)
 * OR
 *   d < a  (second ends before first starts)
 *
 */

/**
 * 57. Insert Interval
 */
func insert(intervals [][]int, newInterval []int) [][]int {
	before, after := make([][]int, 0), make([][]int, 0)
	for i := 0; i < len(intervals); i++ {
		interval := intervals[i]
		if interval[1] < newInterval[0] {
			before = append(before, interval)
		} else if newInterval[1] < interval[0] {
			after = append(after, interval)
		} else {
			newInterval[0] = min(newInterval[0], interval[0])
			newInterval[1] = max(newInterval[1], interval[1])
		}
	}
	res := append(before, newInterval)
	res = append(res, after...)
	return res
}

/**
 * 56. Merge Intervals
 *
 * [[1,4],[2,3]] => [[1,4]]
 *
 * merge intervals template
 */
func merge(intervals [][]int) [][]int {
	// step 1: sort by start time
	sort.Slice(intervals, func(i, j int) bool {
		return intervals[i][0] < intervals[j][0]
	})

	// step 2: seed with the first interval, then fold each later one into the last merged
	merged := [][]int{intervals[0]}
	for _, interval := range intervals[1:] {
		last := merged[len(merged)-1]
		if interval[0] <= last[1] { // overlap: merge
			last[1] = max(last[1], interval[1])
		} else { // no overlap: append
			merged = append(merged, interval)
		}
	}
	return merged
}

/**
 * 435. Non-overlapping Intervals
 *
 * return the minimum number of intervals you need to remove to make
 *     the rest of the intervals non-overlapping.
 *
 * A greedy strategy works well here. After sorting intervals by their start time,
 *     we process them from left to right and always keep the interval that ends
 *     earlier when an overlap occurs.
 */
func eraseOverlapIntervals(intervals [][]int) int {
	sort.Slice(intervals, func(i, j int) bool {
		return intervals[i][0] < intervals[j][0]
	})
	erased := 0
	for prev, curr := 0, 1; curr < len(intervals); curr++ {
		if intervals[prev][1] <= intervals[curr][0] {
			prev = curr
		} else {
			erased++
			if intervals[prev][1] > intervals[curr][1] {
				prev = curr
			}
		}
	}
	return erased
}

func eraseOverlapIntervalsSortByEndTime(intervals [][]int) int {
	sort.Slice(intervals, func(i, j int) bool {
		return intervals[i][1] < intervals[j][1]
	})
	erased := 0
	for prev, curr := 0, 1; curr < len(intervals); curr++ {
		if intervals[curr][0] < intervals[prev][1] {
			erased++
		} else {
			prev = curr
		}
	}
	return erased
}

/**
 * 986. Interval List Intersections
 *
 * interval intersections template, two pointers
 */
func intervalIntersection(firstList [][]int, secondList [][]int) [][]int {
	intersections := [][]int{}
	for i, j := 0, 0; i < len(firstList) && j < len(secondList); {
		// find overlap
		start := max(firstList[i][0], secondList[j][0])
		end := min(firstList[i][1], secondList[j][1])
		if start <= end {
			intersections = append(intersections, []int{start, end})
		}

		// advance the pointer with the smaller end: that interval can't overlap anything later
		if firstList[i][1] < secondList[j][1] {
			i++
		} else {
			j++
		}
	}

	return intersections
}

/**
 * 252. Meeting Rooms
 *
 * check if there's overlap
 */
func canAttendMeetings(intervals []Interval) bool {
	sort.Slice(intervals, func(i, j int) bool {
		return intervals[i].Start < intervals[j].Start
	})

	for i := 1; i < len(intervals); i++ {
		if intervals[i].Start < intervals[i-1].End {
			return false
		}
	}

	return true
}

/**
 * 253. Meeting Rooms II
 *
 * find the minimum number of rooms required to schedule all meetings without any conflicts.
 *
 * Two pointers: sort starts and ends separately; advance end pointer when a room frees up.
 */
func minMeetingRooms(intervals []Interval) int {
	starts := make([]int, len(intervals))
	ends := make([]int, len(intervals))
	for i, iv := range intervals {
		starts[i] = iv.Start
		ends[i] = iv.End
	}
	sort.Ints(starts)
	sort.Ints(ends)

	rooms, endPtr := 0, 0
	for _, start := range starts {
		if start < ends[endPtr] {
			rooms++
		} else {
			endPtr++
		}
	}
	return rooms
}

// Sweep line: accumulate +1 at each start, -1 at each end, track peak.
func minMeetingRoomsSweepLine(intervals []Interval) int {
	timeline := make(map[int]int)
	for _, meeting := range intervals {
		timeline[meeting.Start]++
		timeline[meeting.End]--
	}

	timePoints := make([]int, 0, len(timeline))
	for timePoint := range timeline {
		timePoints = append(timePoints, timePoint)
	}
	sort.Ints(timePoints)

	rooms, maxRooms := 0, 0
	for _, timePoint := range timePoints {
		rooms += timeline[timePoint]
		maxRooms = max(maxRooms, rooms)
	}
	return maxRooms
}

// Min-heap: process meetings by start time, heap holds the end time of every room in use.
func minMeetingRoomsMinHeap(intervals []Interval) int {
	// sort meetings by start time
	sort.Slice(intervals, func(i, j int) bool {
		return intervals[i].Start < intervals[j].Start
	})

	// min-heap of end times — tracks when each room becomes free
	minHeap := &EndTimeHeap{}
	for _, meeting := range intervals {
		if minHeap.Len() > 0 && (*minHeap)[0] <= meeting.Start {
			// earliest-ending room is free — reuse it
			heap.Pop(minHeap)
		}
		// assign meeting to room (new or reused)
		heap.Push(minHeap, meeting.End)
	}

	return minHeap.Len()
}

// min-heap ordered by end time
type EndTimeHeap []int

func (h EndTimeHeap) Len() int           { return len(h) }
func (h EndTimeHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h EndTimeHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }

func (h *EndTimeHeap) Push(x any) {
	*h = append(*h, x.(int))
}

func (h *EndTimeHeap) Pop() any {
	old := *h
	item := old[len(old)-1]
	*h = old[:len(old)-1]
	return item
}

/**
 * 1094. Car Pooling
 */
func carPooling(trips [][]int, capacity int) bool {
	type event struct {
		pos, delta int
	}

	// each trip generates a board and alight event
	events := make([]event, 0, len(trips)*2)
	for _, trip := range trips {
		numPassengers, from, to := trip[0], trip[1], trip[2]
		events = append(events, event{pos: from, delta: +numPassengers}) // board
		events = append(events, event{pos: to, delta: -numPassengers})   // off-board
	}

	// sort by position; alight before board at same position
	// (passengers leave before new ones board at the same stop)
	sort.Slice(events, func(i, j int) bool {
		if events[i].pos != events[j].pos {
			return events[i].pos < events[j].pos
		}
		return events[i].delta < events[j].delta // negative delta first
	})

	currentPassengers := 0
	for _, e := range events {
		currentPassengers += e.delta
		if currentPassengers > capacity {
			return false
		}
	}
	return true
}

// Difference array alternative: the constraints bound every stop to 0 <= from < to <= 1000,
// so index the stops directly instead of sorting events. O(n + 1001) time, O(1001) space,
// against O(n log n) for the event sort above.
// diff[s] is the net change in passengers at stop s. A prefix sum over diff gives the load
// between stops. Drop-offs and pickups at the same stop cancel inside one diff[s], so the
// "alight before board" tie-break comes for free.
func carPoolingDifferenceArray(trips [][]int, capacity int) bool {
	var diff [1001]int
	for _, trip := range trips {
		numPassengers, from, to := trip[0], trip[1], trip[2]
		diff[from] += numPassengers // board
		diff[to] -= numPassengers   // off-board
	}

	currentPassengers := 0
	for _, delta := range diff {
		currentPassengers += delta
		if currentPassengers > capacity {
			return false
		}
	}
	return true
}

/**
 * 759. Employee Free Time
 *
 * Write a function to find the common free time for all employees from a list called schedule.
 * Each employee's schedule is represented by a list of non-overlapping intervals sorted by start times.
 * The function should return a list of finite, non-zero length intervals where all employees are free, also sorted in order.
 *
 * Input: schedule = [[[2,4],[7,10]],[[1,5]],[[6,9]]]
 * Output: [(5,6)]
 * Explanation: The three employees collectively have only one common free time interval, which is from 5 to 6.
 *
 */
func employeeFreeTime(schedule [][][]int) [][]int {
	// Step 1: flatten all intervals
	flattened := make([][]int, 0)
	for _, employee := range schedule {
		flattened = append(flattened, employee...)
	}

	// Step 2: sort by start time
	sort.Slice(flattened, func(i, j int) bool {
		return flattened[i][0] < flattened[j][0]
	})

	// Step 3: merge overlapping intervals
	merged := [][]int{flattened[0]} // ← seed with first interval
	for _, interval := range flattened[1:] {
		last := merged[len(merged)-1]
		if last[1] < interval[0] {
			merged = append(merged, interval)
		} else {
			last[1] = max(last[1], interval[1])
		}
	}

	// Step 4: gaps between merged intervals = free time
	freeTimes := make([][]int, 0)
	for i := 1; i < len(merged); i++ {
		freeTimes = append(freeTimes, []int{merged[i-1][1], merged[i][0]})
	}

	return freeTimes
}

// K-way merge alternative: each employee's list is already sorted, so a min-heap holding one
// cursor per employee yields every interval in start order without the full sort.
// O(n log k) time and O(k) heap space for n intervals across k employees, against O(n log n)
// for flatten + sort above. It also leaves schedule unmodified.
// Free time is any gap between the furthest end seen so far and the next start.
func employeeFreeTimeHeap(schedule [][][]int) [][]int {
	h := &EmployeeCursorHeap{schedule: schedule}
	for employee := range schedule {
		if len(schedule[employee]) > 0 {
			h.cursors = append(h.cursors, scheduleCursor{employee: employee, index: 0})
		}
	}
	heap.Init(h)

	// seed with the earliest start, so the first interval opens no gap
	first := h.cursors[0]
	prevEnd := schedule[first.employee][first.index][0]

	freeTimes := make([][]int, 0)
	for h.Len() > 0 {
		c := heap.Pop(h).(scheduleCursor)
		interval := schedule[c.employee][c.index]
		if prevEnd < interval[0] { // nobody is busy between prevEnd and this start
			freeTimes = append(freeTimes, []int{prevEnd, interval[0]})
		}
		prevEnd = max(prevEnd, interval[1])

		// advance this employee's cursor to their next interval
		if c.index+1 < len(schedule[c.employee]) {
			heap.Push(h, scheduleCursor{employee: c.employee, index: c.index + 1})
		}
	}
	return freeTimes
}

// position in one employee's schedule: schedule[employee][index]
type scheduleCursor struct {
	employee, index int
}

// min-heap of cursors, ordered by the start of the interval each cursor points at
type EmployeeCursorHeap struct {
	schedule [][][]int
	cursors  []scheduleCursor
}

func (h EmployeeCursorHeap) Len() int { return len(h.cursors) }
func (h EmployeeCursorHeap) Less(i, j int) bool {
	a, b := h.cursors[i], h.cursors[j]
	return h.schedule[a.employee][a.index][0] < h.schedule[b.employee][b.index][0]
}
func (h EmployeeCursorHeap) Swap(i, j int) { h.cursors[i], h.cursors[j] = h.cursors[j], h.cursors[i] }

func (h *EmployeeCursorHeap) Push(x any) {
	h.cursors = append(h.cursors, x.(scheduleCursor))
}

func (h *EmployeeCursorHeap) Pop() any {
	old := h.cursors
	item := old[len(old)-1]
	h.cursors = old[:len(old)-1]
	return item
}

/*
 * 1229. Meeting Scheduler
 * Given the availability time slots arrays slots1 and slots2 of two people and a meeting duration,
 * return the earliest time slot that works for both of them and is of duration length.
 * If there is no common time slot that satisfies the requirements, return an empty array.
 *
 * Example 1:
 * Input:  slots1 = [[10,50],[60,120],[140,210]]
 *        slots2 = [[0,15],[60,70]]
 *        duration = 8
 * Output: [60,68]
 * Example 2:
 * Input:  slots1 = [[10,50],[60,120],[140,210]]
 *        slots2 = [[0,15],[60,70]]
 *        duration = 12
 * Output: []
 *
 * Two-pointer sweep: at each step, compute overlapStart = max(s1, s2), overlapEnd = min(e1, e2).
 * If overlapEnd - overlapStart >= duration, return [overlapStart, overlapStart + duration]. Advance the pointer whose slot ends earlier.
 */
func minAvailableDuration(slots1 [][]int, slots2 [][]int, duration int) []int {
	sort.Slice(slots1, func(i, j int) bool { return slots1[i][0] < slots1[j][0] })
	sort.Slice(slots2, func(i, j int) bool { return slots2[i][0] < slots2[j][0] })

	left, right := 0, 0
	for left < len(slots1) && right < len(slots2) {
		overlapStart := max(slots1[left][0], slots2[right][0])
		overlapEnd := min(slots1[left][1], slots2[right][1])

		if overlapEnd-overlapStart >= duration {
			return []int{overlapStart, overlapStart + duration}
		}

		// Slot that ends earlier cannot overlap with anything the other pointer
		// hasn't seen yet — safe to discard it.
		if slots1[left][1] < slots2[right][1] {
			left++
		} else {
			right++
		}
	}
	return []int{}
}
