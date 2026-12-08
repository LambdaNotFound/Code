package monoqueue

/**
 * A monotonic queue keeps a window's candidates in sorted order of value.
 * Decreasing from front to back: before pushing x, pop every value smaller
 * than x off the back. None of them can be the max while x is in the window,
 * so the front is the window's max. Increasing mirrors it for the min: pop
 * every value larger than x, and the front is the window's min. Each element
 * is pushed and popped at most once, so a whole pass is O(n).
 */

/**
 * 239. Sliding Window Maximum
 *
 * Keep a decreasing queue of indices: drop the front once it leaves the
 * window, pop smaller values off the back, push i, and once the first window
 * is full the front is its max. It holds indices, not values, so the front can
 * be checked against the window's left edge.
 *
 * Input: nums = [1,3,-1,-3,5,3,6,7], k = 3
 * Output: [3,3,5,5,6,7]
 *                                             Decreasing Monotonic Queue
 *  Window position                Max         Window
 *  ---------------               -----       --------
 * [1  3  -1] -3  5  3  6  7       3          [1, 2]
 *  1 [3  -1  -3] 5  3  6  7       3          [1, 2, 3]
 *  1  3 [-1  -3  5] 3  6  7       5          [4]
 *  1  3  -1 [-3  5  3] 6  7       5          [4, 5]
 *  1  3  -1  -3 [5  3  6] 7       6          [6]
 *  1  3  -1  -3  5 [3  6  7]      7          [7]
 *
 * Time: O(n)
 * Space: O(k) for the queue, besides the output
 */
func maxSlidingWindow(nums []int, k int) []int {
	result := make([]int, 0, len(nums)-k+1)
	deque := make([]int, 0, k) // indices, their values decreasing from front to back

	for i, num := range nums {
		if len(deque) > 0 && deque[0] <= i-k {
			deque = deque[1:] // the front left the window; one index leaves per step
		}

		for len(deque) > 0 && nums[deque[len(deque)-1]] < num {
			deque = deque[:len(deque)-1]
		}
		deque = append(deque, i)

		if i >= k-1 { // the first window is full
			result = append(result, nums[deque[0]])
		}
	}

	return result
}

/**
 * 1438. Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit
 *
 * Slide a window [left, right] with two monotonic queues of its values:
 * maxDeque decreasing, so maxDeque[0] is the window's max, and minDeque
 * increasing, so minDeque[0] is its min. After adding nums[right], move left
 * up until max - min <= limit. The queues hold values, not indices, so the
 * pops use strict < and >, and equal values all stay: when nums[left] leaves
 * and equals a front, that front is its own entry, the oldest in the window.
 * Two heaps or a sorted multiset of the window also work, in O(n log n).
 *
 * Time: O(n)
 * Space: O(n) for the queues
 */
func longestSubarray(nums []int, limit int) int {
	maxDeque, minDeque := []int{}, []int{}
	res := 0
	for left, right := 0, 0; right < len(nums); right++ {
		for len(maxDeque) > 0 && maxDeque[len(maxDeque)-1] < nums[right] {
			maxDeque = maxDeque[:len(maxDeque)-1]
		}
		maxDeque = append(maxDeque, nums[right])

		for len(minDeque) > 0 && minDeque[len(minDeque)-1] > nums[right] {
			minDeque = minDeque[:len(minDeque)-1]
		}
		minDeque = append(minDeque, nums[right])

		for maxDeque[0]-minDeque[0] > limit {
			num := nums[left]
			left++

			if num == maxDeque[0] {
				maxDeque = maxDeque[1:]
			}
			if num == minDeque[0] {
				minDeque = minDeque[1:]
			}
		}

		res = max(res, right-left+1)
	}

	return res
}

// longestSubarrayNaive tries every start and extends the end, tracking the
// subarray's min and max as it grows.
// Time: O(n²)
// Space: O(1)
func longestSubarrayNaive(nums []int, limit int) int {
	maxLen := 1
	for i := 0; i < len(nums); i++ {
		minVal, maxVal := nums[i], nums[i]
		for j := i + 1; j < len(nums); j++ {
			minVal = min(minVal, nums[j])
			maxVal = max(maxVal, nums[j])

			if maxVal-minVal <= limit {
				maxLen = max(maxLen, j-i+1)
			}
		}
	}
	return maxLen
}
