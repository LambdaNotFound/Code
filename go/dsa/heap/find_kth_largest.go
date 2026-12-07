package heap

import "container/heap"

/**
 * 215. Kth Largest Element in an Array
 *
 * Keep the k largest values seen in a min-heap: pushing a value and popping
 * the smallest whenever the heap holds k + 1 leaves the kth largest on top.
 * divide_and_conquer/find_kth_largest.go has the O(n) quickselect.
 *
 * Time: O(n log k)
 * Space: O(k)
 */
func findKthLargest(nums []int, k int) int {
	minHeap := &Heap[int]{
		less: func(i, j int) bool {
			return i < j
		},
	}

	for _, num := range nums {
		heap.Push(minHeap, num)
		if minHeap.Len() > k {
			heap.Pop(minHeap)
		}
	}

	return heap.Pop(minHeap).(int)
}
