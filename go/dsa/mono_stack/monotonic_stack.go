package monostack

/**
 * Monotonic stack template:
 *
 *    for loop over items {
 *        while !stack.empty() && stack.top() <> item{
 *            stack.pop()
 *            processing
 *        }
 *
 *        stack.push(item)
 *    }
 */

/**
 * 42. Trapping Rain Water <- Monotonic Descending Stack
 *
 * Monotonic descending stack storing the index
 * popping all the heights on stack
 * when hitting a right height > stack.top()
 *
 *    S = height * length
 *      = (shorter of (left, right) - bottom) * length
 *      = (min(height[left], height[i]) - bottom) * (i - 1 - left)
 *             stack.top()                stack.top(), pop()
 *
 *    X
 *    X X       #
 *    X X       #
 *    X X X X . #
 *    X X X X X #
 *    -----------
 *          t b i
 *                   stack stores left side index such that
 *    X                  height[stack.Top()] >= right
 *    X X . . . #    otherwise, keep popping and adding water
 *    X X . . . #
 *    X X X X * #    monotonic stack, elements < right will be popped
 *    X X X X X #
 *    -----------
 *      t b     i
 *
 * Time: O(n), each index pushed and popped once
 * Space: O(n) for the stack
 */
func trap(height []int) int {
	res := 0
	st := make([]int, 0) // monotonic decreasing stack of indices

	for i := 0; i < len(height); i++ {
		for len(st) > 0 && height[st[len(st)-1]] < height[i] {
			bottomIdx := st[len(st)-1]
			st = st[:len(st)-1] // pop bottom

			if len(st) == 0 {
				break // no left wall — can't trap water
			}

			leftIdx := st[len(st)-1]

			waterHeight := min(height[leftIdx], height[i]) - height[bottomIdx]
			waterWidth := i - leftIdx - 1
			res += waterHeight * waterWidth
		}
		st = append(st, i)
	}

	return res
}

/**
 * 84. Largest Rectangle in Histogram <- Monotonic Ascending Stack
 *
 * Given an array of integers heights representing the histogram's bar height
 * where the width of each bar is 1, return the area of the largest rectangle in the histogram.
 *
 * Monotonic ascending stack storing the index
 * popping all the heights on stack
 * when hitting a right height < stack.top()
 *
 *            A                        X
 *        X X A                        X
 *      X X X A #                X     X
 *    X X X X A #              X X     X x         monotonic stack, popping out all items > current
 *    -----------              -----------         between i, j, the values are larger than height[j]
 *          t h i                i     j cur
 *
 *            X
 *        X B B
 *      X X B B #     by def, when popping height h,
 *    X X X B B #     all the bars to the right, are >= h
 *    -----------
 *        t h   i
 *
 *            X
 *        C C C
 *      X C C C #
 *    X X C C C #
 *    -----------
 *      t h     i
 *
 * Step i = n stands for a bar of height 0 that flushes the stack; appending
 * a real 0 to heights could write into the caller's array.
 *
 * Time: O(n), each index pushed and popped once
 * Space: O(n) for the stack
 */
func largestRectangleArea(heights []int) int {
	n := len(heights)
	st := make([]int, 0, n)
	res := 0

	for i := 0; i <= n; i++ {
		h := 0 // i == n: the flushing bar
		if i < n {
			h = heights[i]
		}
		for len(st) > 0 && heights[st[len(st)-1]] > h {
			height := heights[st[len(st)-1]]
			st = st[:len(st)-1] // pop first

			width := i       // empty stack → extends to index 0
			if len(st) > 0 { // st top is the left boundary
				width = i - st[len(st)-1] - 1 // i-1 - (st.top+1) + 1
			}
			res = max(res, height*width)
		}
		st = append(st, i)
	}

	return res
}

/**
 * 739. Daily Temperatures
 *
 * days to wait until next *warmer* day
 * Input: temperatures = [73,74,75,71,69,72,76,73]
 * Output: [1,1,4,2,1,1,0,0]
 *
 * Keep a stack of the days still waiting, their temperatures non-increasing
 * from bottom to top. A warmer day pops every cooler day on top and answers
 * it; days left on the stack at the end keep the 0 from make.
 *
 * Time: O(n), each day pushed and popped once
 * Space: O(n) for the stack
 */
func dailyTemperatures(temperatures []int) []int {
	res := make([]int, len(temperatures))
	st := []int{}
	for i, temp := range temperatures {
		for len(st) > 0 && temperatures[st[len(st)-1]] < temp {
			j := st[len(st)-1]
			st = st[:len(st)-1]
			res[j] = i - j
		}
		st = append(st, i)
	}
	return res
}

// dailyTemperaturesRightToLeft walks from the last day back, keeping a stack
// of the days ahead that can still be someone's next warmer day. Before
// answering day i it pops every day no warmer than i, which i hides from all
// the days before it; the top is then i's answer, and an empty stack leaves
// the 0 from make.
// Time: O(n)
// Space: O(n) for the stack
func dailyTemperaturesRightToLeft(temperatures []int) []int {
	res := make([]int, len(temperatures))
	st := []int{}
	for i := len(temperatures) - 1; i >= 0; i-- {
		for len(st) > 0 && temperatures[st[len(st)-1]] <= temperatures[i] {
			st = st[:len(st)-1]
		}
		if len(st) > 0 {
			res[i] = st[len(st)-1] - i
		}
		st = append(st, i)
	}
	return res
}

/**
 * 316. Remove Duplicate Letters
 *
 * smallest in lexicographical order:
 *     A string a is lexicographically smaller than a string b if in the first position where a and b differ,
 *     string a has a letter that appears earlier in the alphabet than the corresponding letter in b.
 *     If the first min(a.length, b.length) characters do not differ, then the shorter string is the lexicographically smaller one.
 *
 * Input: s = "cbacdcbc"
 * Output: "acdb"
 *
 * Build the answer on a stack, left to right, skipping letters already on it.
 * Before pushing a letter, pop every larger letter on top that appears again
 * later: taking its later copy instead puts the smaller letter first. A
 * letter at its last occurrence stays, whatever comes after. s holds only
 * lowercase letters, so arrays of 26 replace maps.
 *
 * Time: O(n), each letter pushed and popped at most once per occurrence
 * Space: O(1) besides the output: 26 letters at most on the stack
 */
func removeDuplicateLetters(s string) string {
	var lastIndex [26]int
	for i := range s {
		lastIndex[s[i]-'a'] = i
	}

	stack := []byte{}
	var inStack [26]bool
	for i := range s {
		c := s[i]
		if inStack[c-'a'] {
			continue
		}

		for len(stack) > 0 && stack[len(stack)-1] > c && lastIndex[stack[len(stack)-1]-'a'] > i {
			inStack[stack[len(stack)-1]-'a'] = false
			stack = stack[:len(stack)-1]
		}

		inStack[c-'a'] = true
		stack = append(stack, c)
	}

	return string(stack)
}
