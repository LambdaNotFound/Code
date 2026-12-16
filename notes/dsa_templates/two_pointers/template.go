// Package twopointers holds the two-pointer templates: opposite ends, fix one
// then pair, read/write compaction, three-way partition, and a walk over two
// sequences. Lines marked SLOT change from problem to problem.
package twopointers

import "slices"

// PairWithSum returns indices i < j of a sorted slice with
// nums[i]+nums[j] == target. Opposite ends: each step drops one index that
// can't be in any answer, because every pair outside [left, right] is ruled
// out. 11, 167, 977.
func PairWithSum(nums []int, target int) (int, int, bool) {
	for left, right := 0, len(nums)-1; left < right; {
		sum := nums[left] + nums[right]
		switch {
		case sum == target: // SLOT: the condition that ends the search
			return left, right, true
		case sum < target: // SLOT: which side can't be in any answer
			left++
		default:
			right--
		}
	}
	return 0, 0, false
}

// ThreeSum returns every unique triplet that sums to zero, sorting nums in
// place. Fix the first element, run opposite ends on the rest, and skip equal
// neighbors so no triplet repeats. 15, 16; add one more fixed loop for 18.
func ThreeSum(nums []int) [][]int {
	slices.Sort(nums)
	var res [][]int
	for i := 0; i < len(nums)-2; i++ {
		if i > 0 && nums[i] == nums[i-1] {
			continue // same first element, same triplets
		}
		if nums[i] > 0 {
			break // SLOT: prune once no triplet can reach the target
		}
		left, right := i+1, len(nums)-1
		for left < right {
			sum := nums[i] + nums[left] + nums[right]
			switch {
			case sum < 0:
				left++
			case sum > 0:
				right--
			default:
				res = append(res, []int{nums[i], nums[left], nums[right]})
				for left < right && nums[left] == nums[left+1] {
					left++
				}
				for left < right && nums[right] == nums[right-1] {
					right--
				}
				left++
				right--
			}
		}
	}
	return res
}

// RemoveDuplicates compacts a sorted slice in place so each value appears at
// most k times, and returns the new length. Read/write pointers: the range
// reads every element, write marks the end of the kept prefix nums[:write].
// 26 (k=1), 80 (k=2); 27 and 283 only change the keep test.
func RemoveDuplicates(nums []int, k int) int {
	write := 0
	for _, x := range nums {
		if write < k || x != nums[write-k] { // SLOT: keep x?
			nums[write] = x
			write++
		}
	}
	return write
}

// SortColors sorts 0s, 1s and 2s in one pass (Dutch national flag). Regions:
// [0,low) are 0s, [low,mid) are 1s, [mid,high] are unseen, (high,end] are 2s.
// 75, and any three-way partition around a pivot.
func SortColors(nums []int) {
	low, mid, high := 0, 0, len(nums)-1
	for mid <= high {
		switch nums[mid] { // SLOT: classify as less, equal or greater
		case 0:
			nums[low], nums[mid] = nums[mid], nums[low]
			low++
			mid++
		case 1:
			mid++
		default:
			nums[mid], nums[high] = nums[high], nums[mid]
			high-- // mid stays: the value swapped in is unseen
		}
	}
}

// IsSubsequence reports whether s is a subsequence of t. One pointer per
// sequence, each advancing by its own rule. 392, 408, 1570.
func IsSubsequence(s, t string) bool {
	i := 0
	for j := 0; i < len(s) && j < len(t); j++ {
		if s[i] == t[j] { // SLOT: when the first pointer advances
			i++
		}
	}
	return i == len(s)
}
