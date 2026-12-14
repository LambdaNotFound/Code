package stack

import (
	"fmt"
	"strconv"
	"strings"
)

/**
 * 2625. Flatten Deeply Nested Array
 *
 * Given a multi-dimensional array arr and a depth n, return a flattened
 * version of that array: each subarray whose depth is less than n is
 * replaced by its elements. The elements of arr itself have depth 0.
 * LeetCode offers only JavaScript and TypeScript; here an array is []any.
 *
 * Walk arr. A subarray met while n > 0 is flattened with depth n-1 and
 * its elements spread in place; any other element is kept as it is.
 *
 * Time: O(N), N the numbers and subarrays in arr
 * Space: O(N) for the result, plus a call per level flattened (at most n)
 */

/**
 * Example 1:
 *
 * Input
 * arr = [1, 2, 3, [4, 5, 6], [7, 8, [9, 10, 11], 12], [13, 14, 15]]
 * n = 0
 * Output
 * [1, 2, 3, [4, 5, 6], [7, 8, [9, 10, 11], 12], [13, 14, 15]]
 *
 * Explanation
 * Passing a depth of n=0 will always result in the original array. This is because the smallest possible depth of a subarray (0) is not less than n=0. Thus, no subarray should be flattened.
 * Example 2:
 *
 * Input
 * arr = [1, 2, 3, [4, 5, 6], [7, 8, [9, 10, 11], 12], [13, 14, 15]]
 * n = 1
 * Output
 * [1, 2, 3, 4, 5, 6, 7, 8, [9, 10, 11], 12, 13, 14, 15]
 *
 * Explanation
 * The subarrays starting with 4, 7, and 13 are all flattened. This is because their depth of 0 is less than 1. However [9, 10, 11] remains unflattened because its depth is 1.
 * Example 3:
 *
 * Input
 * arr = [[1, 2, 3], [4, 5, 6], [7, 8, [9, 10, 11], 12], [13, 14, 15]]
 * n = 2
 * Output
 * [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
 *
 * Explanation
 * The maximum depth of any subarray is 1. Thus, all of them are flattened.
 */

func flat(arr []any, n int) []any {
	res := []any{}
	for _, v := range arr {
		if sub, ok := v.([]any); ok && n > 0 {
			res = append(res, flat(sub, n-1)...)
		} else {
			res = append(res, v)
		}
	}
	return res
}

// flatTokens prints arr with %v, splits the text into "[", "]" and numbers,
// and parses that back by recursive descent: a "[" met while n > 0 is
// parsed with n-1 and spread, otherwise kept as one element. Only numbers
// survive the round trip (anything else comes back as 0), and it runs
// about 5x slower than flat on 10^5 numbers in 10^5 subarrays.
// Time: O(N)
// Space: O(N)
func flatTokens(arr []any, n int) []any { // nested array, type has to be []any
	s := fmt.Sprintf("%v", arr) // formats arr using Go's default format verb %v and returns it as a string.
	s = strings.ReplaceAll(s, "[", " [ ")
	s = strings.ReplaceAll(s, "]", " ] ")
	tokens := strings.Fields(s)

	pos := 0
	var parseArr func(n int) []any
	parseArr = func(n int) []any {
		pos++ // consume '['
		result := []any{}
		for tokens[pos] != "]" {
			if tokens[pos] == "[" {
				inner := parseArr(n - 1)
				if n > 0 {
					result = append(result, inner...) // expand
				} else {
					result = append(result, inner) // preserve
				}
			} else {
				num, _ := strconv.Atoi(tokens[pos])
				result = append(result, num)
				pos++
			}
		}
		pos++ // consume ']'
		return result
	}

	return parseArr(n)
}
