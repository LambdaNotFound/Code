package heap

import (
	"container/heap"
	"math"
)

/**
 * 632. Smallest Range Covering Elements from K Lists
 *
 * The heap holds one number from each list; the range from its minimum to the
 * largest of them covers every list. Advancing the list that holds the
 * minimum is the only move that can shrink the range, so try each such range
 * until a list runs out. Strictly smaller widths replace the best, so on a
 * tie the earlier range, with the smaller start, stays.
 *
 * Time: O(N log k), N numbers in all
 * Space: O(k)
 */
func smallestRange(nums [][]int) []int {
	type NumItem struct {
		num      int
		idx      int
		arrayIdx int
	}

	minHeap := &Heap[NumItem]{
		less: func(a, b NumItem) bool {
			return a.num < b.num
		},
	}
	localmax := math.MinInt
	for i, list := range nums {
		localmax = max(localmax, list[0])

		heap.Push(minHeap, NumItem{
			num:      list[0],
			idx:      0,
			arrayIdx: i,
		})
	}

	res := []int{minHeap.items[0].num, localmax}
	for minHeap.Len() > 0 {
		top := heap.Pop(minHeap).(NumItem) // min from the min-heap
		if localmax-top.num < res[1]-res[0] {
			res = []int{top.num, localmax}
		}

		if top.idx == len(nums[top.arrayIdx])-1 {
			break
		}

		nextNum := nums[top.arrayIdx][top.idx+1]
		heap.Push(minHeap, NumItem{
			num:      nextNum,
			idx:      top.idx + 1,
			arrayIdx: top.arrayIdx,
		})

		localmax = max(localmax, nextNum)
	}

	return res
}
