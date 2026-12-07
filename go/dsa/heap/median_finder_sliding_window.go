package heap

import (
	"container/heap"
	"sort"
)

/**
 * 480. Sliding Window Median
 *
 * Two Heaps + Lazy Deletion for Sliding Window Median
 *
 * maxHeap holds the lower half of the window and minHeap the upper half, with
 * the lower half one larger when k is odd, so the median sits on the tops.
 * The value leaving the window is only marked deleted (Heap's Delete) on the
 * half that owns it, and dropped once it reaches a top (Purge); maxSize and
 * minSize count the live values, which is what the balance needs.
 *
 * Time: O(n log n)
 * Space: O(n), since marked values linger until they surface
 */
func medianSlidingWindow(nums []int, k int) []float64 {
	maxHeap := NewHeap(func(a, b int) bool { return a > b }) // the lower half
	minHeap := NewHeap(func(a, b int) bool { return a < b }) // the upper half

	maxSize, minSize := 0, 0
	rebalance := func() {
		// invariant: maxSize == minSize or maxSize == minSize + 1
		if maxSize > minSize+1 {
			// lower half too large → move top of maxHeap to minHeap
			maxHeap.Purge()
			val := heap.Pop(maxHeap).(int)
			maxSize--
			heap.Push(minHeap, val)
			minSize++
		} else if minSize > maxSize {
			// upper half too large → move top of minHeap to maxHeap
			minHeap.Purge()
			val := heap.Pop(minHeap).(int)
			minSize--
			heap.Push(maxHeap, val)
			maxSize++
		}
	}

	add := func(val int) {
		// route to correct half based on value
		maxHeap.Purge()
		if maxHeap.Len() == 0 || val <= maxHeap.Peek() {
			heap.Push(maxHeap, val)
			maxSize++
		} else {
			heap.Push(minHeap, val)
			minSize++
		}
		rebalance()
	}

	remove := func(val int) {
		// tombstone on the heap that logically owns this value
		maxHeap.Purge()
		if val <= maxHeap.Peek() {
			maxHeap.Delete(val)
			maxSize--
		} else {
			minHeap.Delete(val)
			minSize--
		}
		rebalance()
	}

	getMedian := func() float64 {
		maxHeap.Purge()
		minHeap.Purge()
		if k%2 == 1 {
			return float64(maxHeap.Peek())
		}
		return float64(maxHeap.Peek()+minHeap.Peek()) / 2.0
	}

	// seed the first window
	for i := 0; i < k; i++ {
		add(nums[i])
	}

	result := make([]float64, 0, len(nums)-k+1)
	result = append(result, getMedian())

	// slide the window
	for i := k; i < len(nums); i++ {
		add(nums[i])
		remove(nums[i-k])
		result = append(result, getMedian())
	}

	return result
}

// medianSlidingWindowInsertion: naive. Keep the window sorted, insert each
// new value and remove the old one by binary search plus a shift.
// Time: O(n × k)
// Space: O(k)
func medianSlidingWindowInsertion(nums []int, k int) []float64 {
	window := make([]int, k)
	copy(window, nums[:k])
	sort.Ints(window)

	getMedian := func() float64 {
		if k%2 == 1 {
			return float64(window[k/2])
		}
		return float64(window[k/2-1]+window[k/2]) / 2.0
	}

	result := make([]float64, 0, len(nums)-k+1)
	result = append(result, getMedian())

	for i := k; i < len(nums); i++ {
		// insert nums[i] in sorted position
		insertPos := sort.SearchInts(window, nums[i])
		window = append(window, 0)
		copy(window[insertPos+1:], window[insertPos:])
		window[insertPos] = nums[i]

		// remove nums[i-k] from sorted position
		removePos := sort.SearchInts(window, nums[i-k])
		window = append(window[:removePos], window[removePos+1:]...)

		result = append(result, getMedian())
	}

	return result
}
