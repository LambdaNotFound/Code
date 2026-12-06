package design

import "container/heap"

/**
 * 295. Find Median from Data Stream
 *
 * Two heaps: small is a max-heap of the smaller half and large a min-heap of
 * the larger half. Every number passes through one heap into the other, which
 * keeps every number in small <= every number in large. small holds the extra
 * number when the count is odd, so its top is the median then.
 *
 * Time: AddNum O(log n), FindMedian O(1)
 * Space: O(n)
 */
type MedianFinder struct {
	small *IntHeap // max-heap: the smaller half
	large *IntHeap // min-heap: the larger half
}

func ConstructorMedianFinder() MedianFinder {
	return MedianFinder{
		small: NewHeap(func(a, b int) bool {
			return a > b
		}),
		large: NewHeap(func(a, b int) bool {
			return a < b
		}),
	}
}

func (mf *MedianFinder) AddNum(num int) {
	if (mf.small.Len()+mf.large.Len())%2 == 0 { // small gets the extra number
		heap.Push(mf.large, num)
		heap.Push(mf.small, heap.Pop(mf.large))
	} else {
		heap.Push(mf.small, num)
		heap.Push(mf.large, heap.Pop(mf.small))
	}
}

func (mf *MedianFinder) FindMedian() float64 {
	if (mf.small.Len()+mf.large.Len())%2 == 0 {
		return (float64(mf.small.Peek()) + float64(mf.large.Peek())) / 2
	}
	return float64(mf.small.Peek())
}

type IntHeap struct {
	items []int
	less  func(int, int) bool
}

func (h *IntHeap) Less(i, j int) bool { return h.less(h.items[i], h.items[j]) }
func (h *IntHeap) Swap(i, j int)      { h.items[i], h.items[j] = h.items[j], h.items[i] }
func (h *IntHeap) Len() int           { return len(h.items) }
func (h *IntHeap) Peek() int          { return h.items[0] }
func (h *IntHeap) Pop() (v any) {
	h.items, v = h.items[:h.Len()-1], h.items[h.Len()-1]
	return v
}
func (h *IntHeap) Push(v any) { h.items = append(h.items, v.(int)) }

func NewHeap(less func(int, int) bool) *IntHeap {
	return &IntHeap{less: less}
}
