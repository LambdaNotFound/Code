package greedy

import (
	"container/heap"
	"sort"
)

/**
 * 630. Course Schedule III
 *
 * courses[i] = [duration, lastDay]: course i takes duration days, one course
 * at a time, and must be finished by lastDay. Return the most courses you can
 * take.
 *
 * Greedy + max‑heap
 *
 * Sort courses by their end day. Iterate through them, always taking the
 * current course and pushing its duration into a max‑heap. If the total
 * time exceeds the current course's deadline, drop the course with the
 * longest duration (top of the max‑heap). The number of courses remaining
 * in the heap is the maximum count.
 *
 * Dropping the longest course frees the most time for one lost course, and
 * the total fits again at once: the dropped course is at least as long as the
 * current one, so the total is back to at most what it was before, which met
 * an earlier deadline.
 *
 * Time: O(n log n)
 * Space: O(n) for the heap
 */
func scheduleCourse(courses [][]int) int {
	day, maxHeap := 0, &MaxHeap{}

	// Sort by deadline (earliest first)
	sort.Slice(courses, func(i, j int) bool {
		return courses[i][1] < courses[j][1]
	})

	for _, course := range courses {
		duration, lastDay := course[0], course[1]

		// Take this course
		heap.Push(maxHeap, duration)
		day += duration

		// If we exceed the deadline, drop the longest course taken so far
		if day > lastDay {
			day -= heap.Pop(maxHeap).(int)
		}
	}

	return maxHeap.Len()
}

// MaxHeap is a container/heap of ints with the largest on top.
type MaxHeap []int

func (h *MaxHeap) Less(i, j int) bool { return (*h)[i] > (*h)[j] }
func (h *MaxHeap) Swap(i, j int)      { (*h)[i], (*h)[j] = (*h)[j], (*h)[i] }
func (h *MaxHeap) Len() int           { return len(*h) }
func (h *MaxHeap) Pop() (v any) {
	*h, v = (*h)[:h.Len()-1], (*h)[h.Len()-1]
	return v
}
func (h *MaxHeap) Push(v any) { *h = append(*h, v.(int)) }
