// Package heap holds the priority-queue templates: a typed generic heap over
// container/heap, top k with a size-k heap, k-way merge, and two heaps for a
// running median. Lines marked SLOT change from problem to problem.
package heap

import "container/heap"

// Heap is a binary heap ordered by less: less(a, b) means a comes out first.
// It wraps container/heap so callers get typed Push and Pop, and one type
// covers min-heaps, max-heaps and heaps of structs.
type Heap[T any] struct {
	items []T
	less  func(a, b T) bool
}

// NewHeap returns an empty heap ordered by less.
func NewHeap[T any](less func(a, b T) bool) *Heap[T] {
	return &Heap[T]{less: less}
}

func (h *Heap[T]) Len() int  { return len(h.items) }
func (h *Heap[T]) Peek() T   { return h.items[0] }
func (h *Heap[T]) Push(x T)  { heap.Push((*adapter[T])(h), x) }
func (h *Heap[T]) Pop() T    { return heap.Pop((*adapter[T])(h)).(T) }
func (h *Heap[T]) Fix(i int) { heap.Fix((*adapter[T])(h), i) }

// adapter has Heap's fields and implements heap.Interface, so Heap's own
// method set stays typed.
type adapter[T any] Heap[T]

func (a *adapter[T]) Len() int           { return len(a.items) }
func (a *adapter[T]) Less(i, j int) bool { return a.less(a.items[i], a.items[j]) }
func (a *adapter[T]) Swap(i, j int)      { a.items[i], a.items[j] = a.items[j], a.items[i] }
func (a *adapter[T]) Push(x any)         { a.items = append(a.items, x.(T)) }
func (a *adapter[T]) Pop() any {
	n := len(a.items)
	x := a.items[n-1]
	a.items = a.items[:n-1]
	return x
}

// KthLargest returns the kth largest value. A min-heap holds the k largest
// values seen so far; its top is the smallest of them, which is the answer.
// O(n log k). 215, 703, 347, 973, 692.
func KthLargest(nums []int, k int) int {
	h := NewHeap(func(a, b int) bool { return a < b }) // SLOT: the ordering key
	for _, v := range nums {
		h.Push(v)
		if h.Len() > k {
			h.Pop() // the smallest can't be in the top k
		}
	}
	return h.Peek()
}

// MergeKSorted merges k sorted slices. The heap holds one cursor per input,
// keyed by its current value; pop the smallest and advance that cursor.
// O(n log k). 23, 373, 378, 632.
func MergeKSorted(lists [][]int) []int {
	type cursor struct{ val, list, idx int }
	h := NewHeap(func(a, b cursor) bool { return a.val < b.val })
	for i, l := range lists {
		if len(l) > 0 {
			h.Push(cursor{l[0], i, 0})
		}
	}
	var out []int
	for h.Len() > 0 {
		c := h.Pop()
		out = append(out, c.val) // SLOT: what to do with the current minimum
		if next := c.idx + 1; next < len(lists[c.list]) {
			h.Push(cursor{lists[c.list][next], c.list, next})
		}
	}
	return out
}

// MedianFinder keeps the median of a stream with two heaps: low is a
// max-heap of the smaller half, high a min-heap of the larger half, and low
// has the same size as high or one more. 295; 480 adds lazy deletion.
type MedianFinder struct {
	low, high *Heap[int]
}

// NewMedianFinder returns an empty finder.
func NewMedianFinder() *MedianFinder {
	return &MedianFinder{
		low:  NewHeap(func(a, b int) bool { return a > b }),
		high: NewHeap(func(a, b int) bool { return a < b }),
	}
}

// AddNum adds x in O(log n). Routing x through low means low's largest moves
// up, which keeps every value in low <= every value in high.
func (m *MedianFinder) AddNum(x int) {
	m.low.Push(x)
	m.high.Push(m.low.Pop())
	if m.high.Len() > m.low.Len() {
		m.low.Push(m.high.Pop())
	}
}

// FindMedian returns the median in O(1); at least one number must be added.
func (m *MedianFinder) FindMedian() float64 {
	if m.low.Len() > m.high.Len() {
		return float64(m.low.Peek())
	}
	return float64(m.low.Peek()+m.high.Peek()) / 2
}
