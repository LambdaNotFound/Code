// Package monoqueue holds the monotonic deque: a queue kept sorted by
// popping from the back whatever a new element makes useless, so the front
// is always the extreme of the current window. Each index enters and leaves
// once, so a whole pass is O(n). Lines marked SLOT change per problem.
//
// A Go slice serves as the deque: append pushes the back, s[:len(s)-1] pops
// it, s[1:] pops the front. The dropped prefix is freed when append next
// reallocates.
package monoqueue

// MaxSlidingWindow returns the maximum of every window of size k. The deque
// holds indices whose values strictly decrease from front to back; an index
// leaves the front once it falls out of the window. 239, 1696.
func MaxSlidingWindow(nums []int, k int) []int {
	out := make([]int, 0, len(nums)-k+1)
	var q []int
	for i, x := range nums {
		for len(q) > 0 && nums[q[len(q)-1]] <= x { // SLOT: >= keeps the minimum
			q = q[:len(q)-1]
		}
		q = append(q, i)
		if q[0] <= i-k { // front left the window
			q = q[1:]
		}
		if i >= k-1 {
			out = append(out, nums[q[0]])
		}
	}
	return out
}

// LongestSubarray returns the length of the longest subarray whose max and
// min differ by at most limit: a variable window with two deques, one for
// the max and one for the min. They hold values, duplicates kept, so the
// left edge pops a front only when it equals the value leaving. 1438.
func LongestSubarray(nums []int, limit int) int {
	var maxQ, minQ []int
	best, left := 0, 0
	for right, x := range nums {
		for len(maxQ) > 0 && maxQ[len(maxQ)-1] < x {
			maxQ = maxQ[:len(maxQ)-1]
		}
		maxQ = append(maxQ, x)
		for len(minQ) > 0 && minQ[len(minQ)-1] > x {
			minQ = minQ[:len(minQ)-1]
		}
		minQ = append(minQ, x)
		for maxQ[0]-minQ[0] > limit { // SLOT: window validity
			if maxQ[0] == nums[left] {
				maxQ = maxQ[1:]
			}
			if minQ[0] == nums[left] {
				minQ = minQ[1:]
			}
			left++
		}
		best = max(best, right-left+1)
	}
	return best
}

// ShortestSubarray returns the length of the shortest subarray with sum at
// least k, or -1. Negative numbers rule out a plain sliding window, so the
// deque runs over prefix sums instead: indices with increasing prefix
// values. The front pops once it has produced its best (shortest) answer;
// the back pops when a later, smaller prefix makes it a worse start. 862.
func ShortestSubarray(nums []int, k int) int {
	prefix := make([]int, len(nums)+1)
	for i, x := range nums {
		prefix[i+1] = prefix[i] + x
	}
	best := len(nums) + 1
	var q []int
	for j, p := range prefix {
		for len(q) > 0 && p-prefix[q[0]] >= k {
			best = min(best, j-q[0])
			q = q[1:]
		}
		for len(q) > 0 && prefix[q[len(q)-1]] >= p {
			q = q[:len(q)-1]
		}
		q = append(q, j)
	}
	if best > len(nums) {
		return -1
	}
	return best
}
