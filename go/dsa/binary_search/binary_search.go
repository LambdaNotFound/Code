package binarysearch

import "sort"

/**
 *	Lower bound — first index where a[i] >= target
 *	lowerBound := sort.Search(n, func(i int) bool {
 *		return nums[i] >= target
 *	})
 *
 *	found := lowerBound < n && nums[lowerBound] == target
 *
 *	// Upper bound — first index where a[i] > target
 *	upperBound := sort.Search(n, func(i int) bool {
 *		return nums[i] > target
 *	})
 *
 *  found := upperBound > 0 && nums[upperBound - 1] == target
 */

/**
 * for rotated sorted array
 *     compare nums[mid] with nums[right] to determine
 *     which half is strictly sorted
 */

/**
 * // Style 1: inclusive right boundary
 *    left, right := 0, len(nums)-1
 *    for left <= right {
 *        mid := left + (right-left)/2
 *        if nums[mid] == target {
 *            return mid
 *        } else if ... {
 *            left = mid + 1
 *        } else {
 *            right = mid - 1  // mid-1 since right is inclusive
 *        }
 *    }
 *    return -1
 *
 * // Style 1': exclusive right boundary
 *    left, right := 0, len(nums)  // right is exclusive
 *    for left < right {
 *        mid := left + (right-left)/2
 *        if nums[mid] == target {
 *            return mid
 *        } else if ... {
 *           left = mid + 1
 *        } else {
 *           right = mid      // NOT mid-1 since right is exclusive
 *        }
 *    }
 *    return -1
 */

/**
 * 33. Search in Rotated Sorted Array
 */
func searchRotatedSortedArray(nums []int, target int) int {
	left, right := 0, len(nums)-1
	for left <= right {
		mid := left + (right-left)/2
		if nums[mid] == target {
			return mid
		}

		if nums[mid] < nums[right] {
			if nums[mid] < target && target <= nums[right] {
				left = mid + 1
			} else {
				right = mid - 1 // nums[mid] != target, exclude mid
			}
		} else {
			// if nums[right] < target && target < nums[mid] {
			if nums[left] <= target && target < nums[mid] {
				right = mid - 1 // nums[mid] != target, exclude mid
			} else {
				left = mid + 1
			}
		}
	}
	return -1
}

/**
 * 81. Search in Rotated Sorted Array II
 *     (not necessarily with distinct values)
 * Why right-- works: nums[mid] is not the target, so when nums[right] equals nums[mid],
 *     nums[right] is not the target either, and removing it loses nothing.
 *     It removes only one element, so the worst case (nearly all equal) is O(n).
 */
func searchRotatedSortedArrayII(nums []int, target int) bool {
	left, right := 0, len(nums)-1
	for left <= right {
		mid := left + (right-left)/2
		if nums[mid] == target {
			return true
		}

		if nums[mid] < nums[right] {
			if nums[mid] < target && target <= nums[right] {
				left = mid + 1
			} else {
				right = mid - 1 // nums[mid] != target, exclude mid
			}
		} else if nums[mid] == nums[right] {
			right-- // safely shrink from the right
		} else {
			if nums[left] <= target && target < nums[mid] {
				right = mid - 1 // nums[mid] != target, exclude mid
			} else {
				left = mid + 1
			}
		}
	}
	return false
}

/**
 * 153. Find Minimum in Rotated Sorted Array
 */
func findMinInRotatedSortedArray(nums []int) int {
	left, right := 0, len(nums)-1
	for left < right {
		mid := left + (right-left)/2
		if nums[mid] < nums[right] { // min is in [left, mid]
			right = mid
		} else { // min is in (mid, right]
			left = mid + 1
		}
	}
	return nums[left] // return nums[right]
}

/**
 * 154. Find Minimum in Rotated Sorted Array II
 *         (not necessarily with distinct values)
 *
 * shrink right when nums[mid] == nums[right], narrow the search by
 * moving right: nums[mid] > nums[right]
 *
 */
func findMinInRotatedSortedArrayII(nums []int) int {
	left, right := 0, len(nums)-1
	for left < right {
		mid := left + (right-left)/2
		if nums[mid] < nums[right] { // min is in [left, mid]
			right = mid
		} else if nums[mid] == nums[right] {
			right -= 1
		} else { // nums[mid] > nums[right]
			left = mid + 1
		}
	}
	return nums[left] // return nums[right]
}

/*
 * 34. Find First and Last Position of Element in Sorted Array
 *          lower_bound
 *                    upper_bound
 */
func searchRange(nums []int, target int) []int {
	var left, right = 0, len(nums) // [0, len)
	var first, last = -1, -1

	for left < right {
		mid := left + (right-left)/2
		if target > nums[mid] { // lower_bound(), left is the first element >= target
			left = mid + 1
		} else {
			right = mid
		}
	}
	if left < len(nums) && nums[left] == target {
		first = left
	}

	left, right = 0, len(nums)
	for left < right {
		mid := left + (right-left)/2
		if target >= nums[mid] { // upper_bound(), left is the first element > target
			left = mid + 1
		} else {
			right = mid
		}
	}
	if left > 0 && nums[left-1] == target {
		last = left - 1
	}

	return []int{first, last}
}

func searchRangeSearch(nums []int, target int) []int {
	n := len(nums)
	first, last := -1, -1
	lowerBound := sort.Search(n, func(i int) bool {
		return nums[i] >= target
	})
	if lowerBound < n && nums[lowerBound] == target {
		first = lowerBound
	}

	upperBound := sort.Search(n, func(i int) bool {
		return nums[i] > target
	})
	if upperBound > 0 && nums[upperBound-1] == target {
		last = upperBound - 1
	}

	return []int{first, last}
}

/**
 * 278. First Bad Version
 */
var isBadVersion = func(version int) bool { return true } // tests replace it
func firstBadVersion(n int) int {
	left, right := 1, n // versions are numbered from 1
	for left < right {
		mid := left + (right-left)/2
		if isBadVersion(mid) {
			right = mid
		} else {
			left = mid + 1
		}
	}
	return left
}

/**
 * 704. Binary Search
 */
func binarySearch(nums []int, target int) int {
	left, right := 0, len(nums)
	for left < right {
		mid := left + (right-left)/2
		if nums[mid] == target {
			return mid
		} else if nums[mid] < target {
			left = mid + 1
		} else {
			right = mid
		}
	}
	return -1
}

/**
 * 74. Search a 2D Matrix
 */
func searchMatrix(matrix [][]int, target int) bool {
	m, n := len(matrix), len(matrix[0])
	left, right := 0, m*n
	for left < right {
		mid := left + (right-left)/2
		row, col := mid/n, mid%n
		if matrix[row][col] == target {
			return true
		} else if matrix[row][col] < target {
			left = mid + 1
		} else {
			right = mid
		}
	}
	return false
}

/**
 * 240. Search a 2D Matrix II
 *
 * Integers in each row are sorted in ascending from left to right.
 * Integers in each column are sorted in ascending from top to bottom.
 *
 * O(m + n) where m = rows, n = columns.
 */
func searchMatrix2(matrix [][]int, target int) bool {
	if len(matrix) == 0 || len(matrix[0]) == 0 {
		return false
	}

	m, n := len(matrix), len(matrix[0])
	row, col := 0, n-1 // top-right
	for row >= 0 && row < m && col >= 0 && col < n {
		if matrix[row][col] == target {
			return true
		} else if matrix[row][col] > target {
			col--
		} else {
			row++
		}
	}
	return false
}
