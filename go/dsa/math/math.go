package math

import "slices"

/**
 * 1884. Egg Drop With 2 Eggs and N Floors
 *
 * With t drops to spend, drop egg 1 from floor t. If it breaks, egg 2 walks
 * floors 1 to t-1 one at a time, using the t-1 drops left. If it survives,
 * t-1 drops remain for the floors above, so egg 1 next goes t-1 floors higher,
 * then t-2, and so on. So t drops cover t + (t-1) + ... + 1 = t(t+1)/2 floors,
 * and the answer is the least t with t(t+1)/2 >= n.
 *
 * Time: O(√n)
 * Space: O(1)
 */
func twoEggDrop(n int) int {
	t := 1
	for t*(t+1)/2 < n {
		t++
	}
	return t
}

/**
 * 1828. Queries on Number of Points Inside a Circle
 *
 * Check every point against every circle. Point (px, py) is inside circle
 * (cx, cy, r) when (px-cx)² + (py-cy)² <= r²: comparing squares keeps the math
 * in integers with no sqrt, and "<=" counts points on the boundary.
 *
 * Time: O(p × q), p points and q circles
 * Space: O(q) for the answer
 */
func countPoints(points [][]int, queries [][]int) []int {
	answer := make([]int, len(queries))

	for queryIndex, query := range queries {
		centerX, centerY, radius := query[0], query[1], query[2]
		radiusSquared := radius * radius

		count := 0
		for _, point := range points {
			deltaX := point[0] - centerX
			deltaY := point[1] - centerY
			if deltaX*deltaX+deltaY*deltaY <= radiusSquared {
				count++
			}
		}
		answer[queryIndex] = count
	}

	return answer
}

// Follow-up, answer each query in better than O(p): sort the points by x once.
// A circle only reaches points with x in [cx-r, cx+r], and two binary searches
// find that strip, so each circle checks only the points in it. It helps when
// the points spread out along x; when every point falls in the strip, a query
// still costs O(p).
// Time: O(p log p) to sort, then O(log p + points in the strip) per circle
// Space: O(p) for the sorted copy
func countPointsSorted(points [][]int, queries [][]int) []int {
	byX := slices.Clone(points)
	slices.SortFunc(byX, func(a, b []int) int { return a[0] - b[0] })
	firstAtLeast := func(x int) int {
		i, _ := slices.BinarySearchFunc(byX, x, func(point []int, x int) int { return point[0] - x })
		return i
	}

	answer := make([]int, len(queries))
	for queryIndex, query := range queries {
		centerX, centerY, radius := query[0], query[1], query[2]
		for _, point := range byX[firstAtLeast(centerX-radius):firstAtLeast(centerX+radius+1)] {
			deltaX := point[0] - centerX
			deltaY := point[1] - centerY
			if deltaX*deltaX+deltaY*deltaY <= radius*radius {
				answer[queryIndex]++
			}
		}
	}
	return answer
}
