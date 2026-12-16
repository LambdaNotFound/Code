// Package greedy holds the greedy templates: farthest reach, BFS levels
// without a queue, a running balance with restart, interval scheduling by end
// time, and a heap that undoes the worst earlier choice. Each rests on an
// exchange argument: swapping any optimal solution's choice for the greedy
// one never makes it worse. Lines marked SLOT change from problem to problem.
package greedy

import (
	"cmp"
	"container/heap"
	"math"
	"slices"
)

// CanJump reports whether the last index is reachable when nums[i] is the
// longest jump from i. Track the farthest reachable index; fail as soon as i
// passes it. 55.
func CanJump(nums []int) bool {
	reach := 0
	for i, v := range nums {
		if i > reach {
			return false
		}
		reach = max(reach, i+v)
	}
	return true
}

// Jump returns the fewest jumps to the last index. BFS by levels without a
// queue: indices up to end are reachable in jumps jumps, and the next level
// ends at the farthest reach from inside this one. 45, 1024, 1326.
func Jump(nums []int) int {
	jumps, end, farthest := 0, 0, 0
	for i := 0; i < len(nums)-1; i++ {
		farthest = max(farthest, i+nums[i])
		if i == end { // SLOT: the level boundary
			jumps++
			end = farthest
		}
	}
	return jumps
}

// CanCompleteCircuit returns the station to start from to drive the full
// loop, or -1. If total gas covers total cost, some start works. When the
// running tank goes negative at i, no start in [start, i] can work, so restart
// at i+1. 134.
func CanCompleteCircuit(gas, cost []int) int {
	total, tank, start := 0, 0, 0
	for i := range gas {
		d := gas[i] - cost[i]
		total += d
		tank += d
		if tank < 0 {
			start, tank = i+1, 0
		}
	}
	if total < 0 {
		return -1
	}
	return start
}

// EraseOverlapIntervals returns the fewest removals that leave no overlaps,
// sorting intervals in place. Keep the interval that ends first: it leaves
// the most room for the rest. 435, 452, 646.
func EraseOverlapIntervals(intervals [][]int) int {
	slices.SortFunc(intervals, func(a, b []int) int { return cmp.Compare(a[1], b[1]) })
	removed, end := 0, math.MinInt
	for _, iv := range intervals {
		if iv[0] >= end { // SLOT: > if touching intervals overlap
			end = iv[1]
		} else {
			removed++
		}
	}
	return removed
}

// ScheduleCourse returns the most courses ([duration, deadline]) that can be
// finished by their deadlines, sorting courses in place. Take courses in
// deadline order; when the total time passes a deadline, drop the longest
// course taken so far. That keeps the count and frees the most time. 630,
// 871, 1642.
func ScheduleCourse(courses [][]int) int {
	slices.SortFunc(courses, func(a, b []int) int { return cmp.Compare(a[1], b[1]) })
	taken := &maxHeap{}
	time := 0
	for _, c := range courses {
		heap.Push(taken, c[0])
		time += c[0]
		if time > c[1] { // SLOT: when to undo, and which choice
			time -= heap.Pop(taken).(int)
		}
	}
	return taken.Len()
}

// maxHeap implements heap.Interface for ints, largest first.
type maxHeap []int

func (h maxHeap) Len() int           { return len(h) }
func (h maxHeap) Less(i, j int) bool { return h[i] > h[j] }
func (h maxHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *maxHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *maxHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}
