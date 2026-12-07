package heap

import "container/heap"

/**
 * 295. Find Median from Data Stream
 *
 * smallHeap, a max-heap, holds the smaller half and largeHeap, a min-heap,
 * the larger half, with smallHeap one larger after an odd count. Each new
 * number passes through one heap into the other, which keeps every value in
 * smallHeap at most every value in largeHeap.
 *
 * Time: O(log n) for AddNum, O(1) for FindMedian
 * Space: O(n)
 */
type MedianFinder struct {
	largeHeap *Heap[int] // MinHeap, intended to hold the larger half
	smallHeap *Heap[int] // MaxHeap, intended to hold the smaller half
}

func Constructor() MedianFinder {
	return MedianFinder{
		largeHeap: NewHeap(func(a, b int) bool {
			return a < b
		}),
		smallHeap: NewHeap(func(a, b int) bool {
			return a > b
		}),
	}
}

// AddNum: Time: O(log n), Space: O(n)
func (this *MedianFinder) AddNum(num int) {
	sizeLargeHeap, sizeSmallHeap := this.largeHeap.Len(), this.smallHeap.Len()
	if (sizeLargeHeap+sizeSmallHeap)%2 == 0 { // Odd/Even case logic can be swapped
		heap.Push(this.largeHeap, num)
		item := heap.Pop(this.largeHeap)
		heap.Push(this.smallHeap, item)
	} else {
		heap.Push(this.smallHeap, num)
		item := heap.Pop(this.smallHeap)
		heap.Push(this.largeHeap, item)
	}
}

// FindMedian: O(1)
func (this *MedianFinder) FindMedian() float64 {
	total := this.largeHeap.Len() + this.smallHeap.Len()
	if total%2 == 0 {
		return (float64(this.smallHeap.Peek()) + float64(this.largeHeap.Peek())) / 2
	}
	return float64(this.smallHeap.Peek())
}
