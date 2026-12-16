// Package monostack holds the monotonic stack: indices whose values stay
// sorted, so when a new element pops an index, the new element is that
// index's next greater (or smaller) and the element below it on the stack is
// its previous one. Each index is pushed and popped once: O(n). Lines marked
// SLOT change from problem to problem.
package monostack

// NextGreater returns, for each index, the index of the next strictly
// greater element to its right, or -1. The stack holds indices still waiting
// for an answer; their values never increase from bottom to top. 739, 496,
// 503 (circular: loop i over 2n, use i%n, push only in the first pass), 901.
func NextGreater(nums []int) []int {
	next := make([]int, len(nums))
	var stack []int
	for i, x := range nums {
		for len(stack) > 0 && nums[stack[len(stack)-1]] < x { // SLOT: > for next smaller
			next[stack[len(stack)-1]] = i
			stack = stack[:len(stack)-1]
		}
		stack = append(stack, i)
	}
	for _, i := range stack {
		next[i] = -1 // never answered
	}
	return next
}

// LargestRectangle returns the largest rectangle in a histogram. Heights on
// the stack increase; popping bar top at i means i is its first lower bar on
// the right and the new stack top its first lower bar on the left, so the
// rectangle of height heights[top] spans the gap between them. A virtual bar
// of height 0 at the end flushes the stack. 84, 85, 1793.
func LargestRectangle(heights []int) int {
	best := 0
	var stack []int
	for i := range len(heights) + 1 {
		h := 0
		if i < len(heights) {
			h = heights[i]
		}
		for len(stack) > 0 && heights[stack[len(stack)-1]] >= h {
			top := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			left := -1
			if len(stack) > 0 {
				left = stack[len(stack)-1]
			}
			best = max(best, heights[top]*(i-left-1)) // SLOT: what a popped bar contributes
		}
		stack = append(stack, i)
	}
	return best
}

// Trap returns the rain water held between bars. Heights on the stack
// decrease; a taller bar pops the bottom of a basin and fills one horizontal
// layer between itself and the new stack top. 42; the two-pointer version
// needs O(1) space.
func Trap(height []int) int {
	water := 0
	var stack []int
	for i, h := range height {
		for len(stack) > 0 && height[stack[len(stack)-1]] < h {
			bottom := height[stack[len(stack)-1]]
			stack = stack[:len(stack)-1]
			if len(stack) == 0 {
				break // no left wall
			}
			left := stack[len(stack)-1]
			water += (min(height[left], h) - bottom) * (i - left - 1)
		}
		stack = append(stack, i)
	}
	return water
}

// RemoveDuplicateLetters returns the lexicographically smallest subsequence
// that holds every distinct letter of s once. A greedy stack: pop a larger
// letter while it appears again later, so it can be taken there instead.
// 316, 1081; 402 (remove k digits) pops while k > 0 instead.
func RemoveDuplicateLetters(s string) string {
	var last [26]int
	for i := range len(s) {
		last[s[i]-'a'] = i
	}
	var inStack [26]bool
	stack := make([]byte, 0, 26)
	for i := range len(s) {
		c := s[i]
		if inStack[c-'a'] {
			continue
		}
		for len(stack) > 0 {
			top := stack[len(stack)-1]
			if top < c || last[top-'a'] < i { // SLOT: when popping is allowed
				break
			}
			inStack[top-'a'] = false
			stack = stack[:len(stack)-1]
		}
		stack = append(stack, c)
		inStack[c-'a'] = true
	}
	return string(stack)
}
